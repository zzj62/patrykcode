"""Build the per-user Windows package with 64-bit Python 3.12 and Windows Installer."""
import os
from pathlib import Path
from uuid import UUID, uuid5
import msilib as m
from msilib import schema, sequence

root = Path(__file__).resolve().parents[1]
assets = root / "apps/desktop/assets"
runtime = Path(os.environ["LOCALAPPDATA"]) / "Programs/ai.opencode.desktop"
exe = root / "target/release-quick/patrykcode.exe"
output = root / "target/Patrykcode.msi"
family = UUID("a57bd713-c39f-4efb-8c3e-806286029b72")
version = "0.1.0"


def guid(name):
    return "{" + str(uuid5(family, name)).upper() + "}"


if not m.Win64:
    raise SystemExit("Use 64-bit Python")
db = m.init_database(str(output), schema, "Patrykcode", guid(version), version, "Patrykcode")
summary = db.GetSummaryInformation(3)
summary.SetProperty(m.PID_WORDCOUNT, 10)  # Compressed media, no elevation required.
summary.SetProperty(m.PID_PAGECOUNT, 500)
summary.Persist()
sequence.InstallUISequence[:] = [row for row in sequence.InstallUISequence if row[2] > 0]
m.add_tables(db, sequence)
m.add_data(db, "Property", [
    ("UpgradeCode", "{" + str(family).upper() + "}"),
    ("ARPPRODUCTICON", "rabbit.ico"),
    ("ARPNOMODIFY", "1"),
    ("INSTALLLEVEL", "1"),
])
m.add_data(db, "Icon", [("rabbit.ico", m.Binary(str(assets / "icon.ico")))])
cab = m.CAB("patrykcode.cab")
feature = m.Feature(db, "Main", "Patrykcode", "Patrykcode Desktop", 1)


def folder(parent, key, name="."):
    return m.Directory(db, cab, parent, str(root), key, name, 0)


base = folder(None, "TARGETDIR", "SourceDir")
local = folder(base, "LocalAppDataFolder")
programs = folder(local, "UserPrograms", "Programs")
app = folder(programs, "INSTALLDIR", "PATRYK~1|Patrykcode")
media = folder(folder(app, "Assets", "assets"), "Backgrounds", "BACKGR~1|backgrounds")
engine = folder(app, "Runtime", "runtime")
folder(base, "ProgramMenuFolder")
folder(base, "DesktopFolder")


def include(directory, source):
    component = m.make_id("File_" + source.name)
    directory.start_component(component, feature, 0, source.name, guid(component))
    return directory.add_file(source.name, str(source))


program = include(app, exe)
for name in ("mtb", "retratos", "focus", "night", "clip5", "clip6"):
    for ext in (".glass.mp4", ".wav"):
        source = assets / "backgrounds" / (name + ext)
        if source.is_file():
            include(media, source)
for name in ("opencode-cli.exe", "opencode-cli.version", "LICENSE", "THIRD_PARTY_NOTICES.md"):
    include(engine, runtime / name)

for location in ("DesktopFolder", "ProgramMenuFolder"):
    m.add_data(db, "Shortcut", [(
        "Launch" + location, location, "PATRYK~1|Patrykcode", app.component,
        "[#" + program + "]", "--live --patrykcode", "Patrykcode", None,
        "rabbit.ico", 0, 1, "INSTALLDIR",
    )])
cab.commit(db)
print(output)
