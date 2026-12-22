//! Task Scheduler definition for an elevated sign-in start (no UAC prompt), also on battery.

pub const TASK_NAME: &str = "MyStation";
/// The task 0.4.0 and earlier registered, under the old product name.
pub const LEGACY_TASK_NAME: &str = "MyPrecision";

/// Whether a task exported by Task Scheduler runs: neither it nor its trigger is switched off.
pub fn task_runs(xml: &str) -> bool {
    !xml.contains("<Enabled>false</Enabled>")
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;")
}

/// Task Scheduler 1.2 schema. The caller writes it as UTF-16LE with a BOM, as declared.
pub fn task_xml(exe_path: &str, user_id: &str) -> String {
    let exe = escape(exe_path);
    let user = escape(user_id);
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Description>Starts MyStation at sign-in.</Description>
  </RegistrationInfo>
  <Triggers>
    <LogonTrigger>
      <Enabled>true</Enabled>
      <UserId>{user}</UserId>
    </LogonTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <UserId>{user}</UserId>
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>HighestAvailable</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <AllowHardTerminate>true</AllowHardTerminate>
    <StartWhenAvailable>false</StartWhenAvailable>
    <RunOnlyIfNetworkAvailable>false</RunOnlyIfNetworkAvailable>
    <IdleSettings>
      <StopOnIdleEnd>false</StopOnIdleEnd>
      <RestartOnIdle>false</RestartOnIdle>
    </IdleSettings>
    <AllowStartOnDemand>true</AllowStartOnDemand>
    <Enabled>true</Enabled>
    <Hidden>false</Hidden>
    <RunOnlyIfIdle>false</RunOnlyIfIdle>
    <WakeToRun>false</WakeToRun>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>4</Priority>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>{exe}</Command>
    </Exec>
  </Actions>
</Task>
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xml_runs_on_battery() {
        let x = task_xml(r"C:\Program Files\MyStation\mystation.exe", r"PC\DELL");
        assert!(x.contains("<DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>"));
        assert!(x.contains("<StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>"));
        assert!(x.contains("<ExecutionTimeLimit>PT0S</ExecutionTimeLimit>"));
        assert!(x.contains("<RunLevel>HighestAvailable</RunLevel>"));
        assert!(x.contains("<LogonTrigger>"));
        assert!(x.contains(r"<UserId>PC\DELL</UserId>"));
    }

    #[test]
    fn xml_runs_at_normal_priority() {
        // The default 7 is below normal: an interactive app would stutter under load.
        assert!(task_xml("a", "b").contains("<Priority>4</Priority>"));
    }

    #[test]
    fn xml_escapes_path() {
        let x = task_xml(r"C:\Tools & Apps\<my>.exe", r"PC\DELL");
        assert!(x.contains(r"<Command>C:\Tools &amp; Apps\&lt;my&gt;.exe</Command>"));
    }

    #[test]
    fn a_task_switched_off_does_not_run() {
        let xml = task_xml("a", "b");
        assert!(task_runs(&xml));
        assert!(!task_runs(&xml.replace("<Enabled>true</Enabled>", "<Enabled>false</Enabled>")));
        // Task Scheduler leaves out what is at its default.
        assert!(task_runs(&xml.replace("<Enabled>true</Enabled>", "")));
    }

    #[test]
    fn xml_declares_utf16() {
        assert!(task_xml("a", "b").starts_with(r#"<?xml version="1.0" encoding="UTF-16"?>"#));
    }
}
