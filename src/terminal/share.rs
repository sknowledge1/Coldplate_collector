use std::io::{self, BufRead, Write};

use super::Talk;
use crate::folder;
use crate::record::Package;
use crate::send::{
    Problem, SIGN_IN, Sending, Stage, enter_code, finished, may_upload, not_saved, remove_access,
    upload_page, who_and_where,
};
use crate::texts::{tr, trf};

impl<I: BufRead, O: Write> Talk<I, O> {
    pub(super) fn save_as(&mut self, package: &Package, demo: bool) -> io::Result<()> {
        let here = std::env::current_dir().unwrap_or_default();
        // i18n: {0} is a folder; Enter is the key
        let question = trf("Folder (Enter for {0}):", &[&here.display()]);
        loop {
            let said = self.hear(&question)?;
            if self.ended {
                return Ok(());
            }
            let parent = if said.is_empty() {
                here.clone()
            } else if let Some(rest) = said.strip_prefix("~/") {
                std::env::home_dir().unwrap_or_default().join(rest)
            } else {
                said.into()
            };
            match folder::save(package, &parent) {
                Ok(folder) => {
                    // i18n: {0} is the path of a folder
                    self.say(&trf("The files are in {0}.", &[&folder.display()]))?;
                    self.say(&tr("Asking GitHub…"))?;
                    let free = may_upload(package, demo).recv();
                    return match free.unwrap_or(Err(Problem::Stopped)) {
                        Ok(()) => self.say(&upload_page()),
                        Err(problem) => self.say(&problem.text()),
                    };
                }
                Err(error) => self.say(&not_saved(&error))?,
            }
        }
    }

    pub(super) fn send(&mut self, sending: &Sending, open: &dyn Fn(&str)) -> io::Result<bool> {
        let remove = remove_access();
        let mut signed_in = false;
        while let Some(stage) = sending.wait() {
            match stage {
                Stage::Code { code, minutes } => {
                    signed_in = true;
                    self.say(&format!("\n{}\n\n    {code}\n", enter_code(minutes)))?;
                    open(SIGN_IN);
                }
                Stage::Check {
                    account,
                    destination,
                    files,
                    typed,
                } => {
                    for path in &files {
                        self.say(&format!("  {path}"))?;
                    }
                    if !typed.is_empty() {
                        self.say(&folder::as_typed())?;
                    }
                    for line in &typed {
                        self.say(&format!("  {line}"))?;
                    }
                    self.say(&who_and_where(&account, &destination))?;
                    if !self.agree(&tr("Send them now?"), false)? {
                        self.say(&tr("Nothing was sent."))?;
                        self.say(&remove)?;
                        return Ok(false);
                    }
                    sending.agree();
                }
                Stage::Working(doing) => self.say(&doing.text())?,
                Stage::Done { address, earlier } => {
                    self.say(&format!("{} {address}\n{remove}", finished(earlier)))?;
                    return Ok(true);
                }
                Stage::Failed(problem) => {
                    self.say(&problem.text())?;
                    if !problem.again() || !self.agree(&tr("Try again?"), false)? {
                        if signed_in {
                            self.say(&remove)?;
                        }
                        return Ok(false);
                    }
                    sending.again();
                }
            }
        }
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use serde_json::json;

    use super::*;
    use crate::send::access;
    use crate::send::tests::server::{DEVICE, Pretend, TOKEN};
    use crate::send::tests::{package, save_in};

    #[test]
    fn a_terminal_leads_through_it() {
        let github = Pretend::new();
        let run = |answers: &str| {
            let opened = RefCell::new(vec![]);
            let open = |address: &str| opened.borrow_mut().push(address.to_owned());
            let mut talk = Talk::new(answers.as_bytes(), Vec::new());
            let sent = talk.send(&github.send(&package()), &open).unwrap();
            assert_eq!(opened.into_inner(), [SIGN_IN]);
            (sent, String::from_utf8(talk.output).unwrap())
        };
        let (sent, text) = run("\n");
        assert!(!sent);
        assert!(text.contains("    WDJB-MJHT\n"));
        assert!(text.contains("Account: helper."));
        assert!(text.contains("Nothing was sent.\n"));
        assert!(text.trim_end().ends_with(&access()));
        assert!(github.world().written().is_empty());

        for _ in 0..3 {
            github.fail("/git/trees", 500, "", json!({}));
        }
        let (sent, text) = run("yes\ny\n");
        assert!(sent && text.contains("/pull/20"));
        assert!(text.contains("GitHub has a problem right now"));
        let (sent, text) = run("");
        assert!(sent && text.contains("/pull/20"));
        assert!(text.contains("already sent"));
        assert!(!text.contains(TOKEN) && !text.contains(DEVICE));
    }

    #[test]
    fn the_upload_page_is_named_unless_the_project_has_the_files() {
        let github = Pretend::new();
        let parent = save_in("upload-page");
        std::fs::create_dir_all(&parent).unwrap();
        let answer = format!("{}\n", parent.display());
        let run = || {
            let mut talk = Talk::new(answer.as_bytes(), Vec::new());
            talk.save_as(&package(), false).unwrap();
            let said = String::from_utf8(talk.output).unwrap();
            assert!(said.contains("The files are in"), "{said}");
            said
        };
        assert!(run().contains("https://github.com/NAME/virtual_devices/upload/main"));
        github.world().paths.push("fixtures/octo-1020-2");
        let said = run();
        assert!(said.contains("The project already has fixtures/octo-1020-2/"));
        assert!(!said.contains("/upload/main"), "{said}");
        std::fs::remove_dir_all(parent).unwrap();
    }

    #[test]
    fn a_closed_input_puts_no_files_anywhere() {
        let mut talk = Talk::new("".as_bytes(), Vec::new());
        talk.save_as(&package(), false).unwrap();
        let said = String::from_utf8(talk.output).unwrap();
        assert!(!said.contains("The files are in"), "{said}");
    }
}
