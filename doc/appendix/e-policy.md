# Managed Policy

[Contents](README.md)

An organisation may turn features of Studio off for everyone who uses
it on a machine, by a managed policy. Whoever administers the machine
deploys the policy the platform's way. Studio reads it as it starts and
never writes it, and nothing in Studio changes it. What the policy
turns off says "Turned off by your organisation" where it stands: a
menu's item in its row, a button in a tip beside it that the keyboard
reaches and a screen reader names, a panel in its place.

The policy changes only what Studio offers. The server alone decides
what a session may read or do, and a policy grants nothing. A feature
the policy turns off is refused by Studio's backend too, not only
hidden in the window.

## The keys

Each key is true, or absent, to allow its feature, and false to turn it
off.

| Key | When false |
|---|---|
| `adminActs` | the administration acts are off: Cancel Statement and End Connection of a session, a setting set for the session or the database, and users and roles made, changed, granted, revoked and dropped ([Administration](../user/12-administration.md)) |
| `resultExport` | a result's rows are neither copied nor exported: the result's **Copy**, **Export as CSV…** and **Export as Native Rows…**, a cell's **Copy**, **Copy with Headers**, **Copy As** and **Export Selection…**, **Run to CSV File…** and **Run to Native Rows File…**, which say so in the messages, and a table's **Export…** ([Results](../user/06-results.md)) |
| `activityRecordings` | an activity recording is not saved: **Save Recording…** in the monitor's Activity tab says so, and the recording stays in memory alone ([Administration](../user/12-administration.md#activity)) |
| `assistant` | the assistant is off: its panel says so in place of the conversation, and no question is sent to a model ([The Assistant](../user/10-assistant.md)) |
| `connectLinks` | a connection's link is refused: its confirmation says so, with no **Connect** ([Connections](../user/03-connections.md#connecting-from-a-link)); an invitation's link to a live session is read as before |
| `productionWrites` | a production connection writes nothing: each of its transactions begins READ ONLY, and Studio refuses a statement that may write before it is sent, SQLSTATE 25006, as on a read-only connection ([Connections](../user/03-connections.md#environments-and-guards)) |

A key Studio does not know, or a value neither true nor false, is
written to the failures' log ([Files](d-files.md)) and ignored; the
other keys still hold. On macOS, Studio asks for its own keys alone, so
another key a profile forces is not seen. A policy that cannot be read,
as a file that is not JSON, of another format, or longer than 64 KiB,
turns nothing off:
Studio says so in the window until the notice is dismissed, and writes
it to the failures' log.

## policy.json

On Linux and the other Unix systems, the policy is the file
`/etc/turborel-studio/policy.json`, a JSON object of format 1, at most
64 KiB. With no file, nothing is turned off. The machine's administrator
writes it, readable by everyone and writable by root alone:

```json
{
  "format": 1,
  "adminActs": false,
  "resultExport": false,
  "assistant": false,
  "productionWrites": false
}
```

Studio reads it as it starts, so a change takes effect when Studio
starts again.

## macOS

On macOS, the policy is the managed preferences of the domain
`com.turborel.studio`, which a configuration profile forces, deployed by
a device management service or installed by hand in **System Settings >
General > Device Management**. Each key is a property list's `<true/>`
or `<false/>`. A profile installed for the computer forces its values
for every user, and one installed for a user forces them for that user.
Studio asks macOS's preferences for each key and takes a value only if
a profile forces it: a value a user sets themselves, as with
`defaults write com.turborel.studio`, turns nothing off.

A profile of one payload, whose `PayloadType` is the domain:

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>PayloadContent</key>
  <array>
    <dict>
      <key>PayloadType</key>
      <string>com.turborel.studio</string>
      <key>PayloadIdentifier</key>
      <string>com.example.turborel-studio.policy</string>
      <key>PayloadUUID</key>
      <string>5D1E2C3B-4A59-4E6F-8A7B-9C0D1E2F3A4B</string>
      <key>PayloadVersion</key>
      <integer>1</integer>
      <key>adminActs</key>
      <false/>
      <key>resultExport</key>
      <false/>
      <key>assistant</key>
      <false/>
      <key>productionWrites</key>
      <false/>
    </dict>
  </array>
  <key>PayloadDisplayName</key>
  <string>Turborel Studio policy</string>
  <key>PayloadIdentifier</key>
  <string>com.example.turborel-studio</string>
  <key>PayloadScope</key>
  <string>System</string>
  <key>PayloadType</key>
  <string>Configuration</string>
  <key>PayloadUUID</key>
  <string>0A1B2C3D-4E5F-4A6B-8C7D-8E9F0A1B2C3D</string>
  <key>PayloadVersion</key>
  <integer>1</integer>
</dict>
</plist>
```

`PayloadIdentifier` and `PayloadUUID` are the organisation's own: an
identifier in its reversed domain, and a UUID made for the profile.

## Windows

On Windows, the policy is the registry's key
`HKEY_LOCAL_MACHINE\SOFTWARE\Policies\Turborel\Studio`, which Group Policy
or the machine's administrator writes. Each key is a value of its name,
of the type `REG_DWORD`: 0 turns its feature off, and 1 allows it. A
value of another type or number is written to the failures' log and
ignored. With no such key, nothing is turned off. A `.reg` file of the
same policy:

```reg
Windows Registry Editor Version 5.00

[HKEY_LOCAL_MACHINE\SOFTWARE\Policies\Turborel\Studio]
"adminActs"=dword:00000000
"resultExport"=dword:00000000
"assistant"=dword:00000000
"productionWrites"=dword:00000000
```
