; Installer Temaram. Sebelumnya: cargo build --release --target-dir target/rilis
#define AppName "Temaram"
#define AppExe "Temaram.exe"
#define Sumber "..\target\rilis\release\temaram.exe"
#define AppVer GetVersionNumbersString(Sumber)
#define AppVer Copy(AppVer, 1, RPos(".", AppVer) - 1)

[Setup]
AppId={{5D0C7B7E-2F3A-4C55-9E43-7A1B0C64E9D2}
AppName={#AppName}
AppVersion={#AppVer}
AppVerName={#AppName} {#AppVer}
AppPublisher=Okai Wahyudi
VersionInfoVersion={#AppVer}
VersionInfoCompany=Okai Wahyudi
VersionInfoDescription=Setup {#AppName}
DefaultDirName={autopf}\{#AppName}
DisableProgramGroupPage=yes
DisableDirPage=yes
DisableWelcomePage=no
DisableReadyPage=yes
PrivilegesRequired=lowest
; /ALLUSERS memasang untuk semua akun Windows (minta izin admin)
PrivilegesRequiredOverridesAllowed=commandline
UsedUserAreasWarning=no
OutputDir=output
OutputBaseFilename=Setup Temaram {#AppVer}
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
SetupIconFile=..\ikon.ico
UninstallDisplayIcon={app}\{#AppExe}
UninstallDisplayName={#AppName}
WizardStyle=modern windows11
WizardImageFile=samping-1x.bmp,samping-2x.bmp
WizardSmallImageFile=kecil-1x.png,kecil-2x.png
Compression=lzma2/max
SolidCompression=yes
CloseApplications=no

[Messages]
SetupAppTitle=Setup
SetupWindowTitle=Setup - %1
BeveledLabel=apps by Okai Wahyudi
ButtonBack=< &Kembali
ButtonNext=&Lanjut >
ButtonInstall=&Pasang
ButtonCancel=Batal
ClickNext=
ButtonFinish=&Selesai
ButtonYes=&Ya
ButtonNo=&Tidak
ExitSetupTitle=Batalkan Setup
ExitSetupMessage=Pemasangan belum selesai. Kalau dibatalkan sekarang, aplikasi tidak akan terpasang.%n%nBatalkan Setup?
WelcomeLabel1=Selamat datang di Setup [name]
WelcomeLabel2=Setup ini akan memasang [name/ver] di komputer Anda.%n%n[name] meredupkan dan menghangatkan warna layar, juga di monitor yang brightness-nya terkunci.%n%nKlik Lanjut untuk mulai.
WizardSelectTasks=Pilihan tambahan
SelectTasksDesc=Pilih yang ingin dipasang bersama [name].
SelectTasksLabel2=Centang yang Anda inginkan, lalu klik Pasang.
WizardPreparing=Menyiapkan pemasangan
PreparingDesc=Setup sedang menyiapkan pemasangan [name].
WizardInstalling=Memasang
InstallingLabel=Mohon tunggu, [name] sedang dipasang.
StatusExtractFiles=Menyalin file...
StatusCreateIcons=Membuat shortcut...
StatusCreateRegistryEntries=Menyimpan pengaturan...
StatusRunProgram=Menyelesaikan pemasangan...
StatusRollback=Membatalkan perubahan...
FinishedHeadingLabel=Pemasangan selesai
FinishedLabelNoIcons=[name] sudah terpasang di komputer Anda.
FinishedLabel=[name] sudah terpasang di komputer Anda.%n%nIkonnya ada di dekat jam. Kalau tidak terlihat, klik tanda panah kecil di sana.
SetupAlreadyRunning=Setup sudah berjalan.
UninstallAppTitle=Hapus
UninstallAppFullTitle=Hapus %1
ConfirmUninstall=Hapus %1 dari komputer ini?
UninstallStatusLabel=Mohon tunggu, %1 sedang dihapus.
UninstalledAll=%1 sudah dihapus dari komputer ini.

[Tasks]
Name: "desktopicon"; Description: "Buat ikon di Desktop"
Name: "autostart"; Description: "Nyala bersama Windows"; Flags: unchecked

[Files]
Source: "{#Sumber}"; DestDir: "{app}"; DestName: "{#AppExe}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExe}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#AppExe}"; Description: "Buka Temaram sekarang"; Flags: postinstall nowait skipifsilent

[Code]
const
  RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';
  WM_CLOSE = 16;

{ Tutup baik-baik supaya warna layar kembali normal dan file exe bisa diganti. }
procedure TutupTemaram;
var
  W: HWND;
  I: Integer;
begin
  W := FindWindowByClassName('TemaramUtama');
  if W = 0 then Exit;
  PostMessage(W, WM_CLOSE, 0, 0);
  for I := 1 to 50 do
  begin
    Sleep(100);
    if FindWindowByClassName('TemaramUtama') = 0 then Break;
  end;
  Sleep(400);
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  if CurPageID = wpSelectTasks then
    WizardForm.NextButton.Caption := SetupMessage(msgButtonInstall);
end;

{ Sejak 1.1.2 lewat Task Scheduler, sebelumnya lewat kunci Run. }
function NyalaBersamaWindows: Boolean;
var
  S: Variant;
begin
  Result := RegValueExists(HKCU, RunKey, '{#AppName}');
  if Result then Exit;
  try
    S := CreateOleObject('Schedule.Service');
    S.Connect('', '', '', '');
    Result := S.GetFolder('\').GetTask('{#AppName} (' + GetUserNameString + ')').Enabled;
  except
    Result := False;
  end;
end;

{ Aplikasinya sendiri yang mengatur, sebagai pengguna biasa, supaya nanti bisa diubah dari Pengaturan. }
procedure AturAutostart(Nilai: String);
var
  Kode: Integer;
begin
  ExecAsOriginalUser(ExpandConstant('{app}\{#AppExe}'), '--autostart=' + Nilai, '', SW_HIDE, ewWaitUntilTerminated, Kode);
end;

{ Centang mengikuti keadaan sekarang, karena bisa juga diubah dari Pengaturan aplikasi. }
procedure InitializeWizard;
begin
  if not WizardSilent then
    if NyalaBersamaWindows then
      WizardSelectTasks('autostart')
    else
      WizardSelectTasks('!autostart');
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  TutupTemaram;
  Result := '';
end;

procedure CurStepChanged(Step: TSetupStep);
begin
  if Step <> ssPostInstall then Exit;
  if WizardIsTaskSelected('autostart') then
    AturAutostart('nyala')
  else
    AturAutostart('mati');
end;

procedure CurUninstallStepChanged(Step: TUninstallStep);
var
  D: String;
  Kode: Integer;
begin
  if Step = usUninstall then
  begin
    TutupTemaram;
    Exec(ExpandConstant('{app}\{#AppExe}'), '--autostart=hapus-semua', '', SW_HIDE, ewWaitUntilTerminated, Kode);
    RegDeleteValue(HKCU, RunKey, '{#AppName}');
  end;
  D := ExpandConstant('{userappdata}\{#AppName}');
  if (Step = usPostUninstall) and DirExists(D) then
    if SuppressibleMsgBox('Hapus juga pengaturan Temaram yang tersimpan di komputer ini?', mbConfirmation, MB_YESNO, IDNO) = IDYES then
      DelTree(D, True, True, True);
end;
