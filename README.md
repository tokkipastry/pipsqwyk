# pipsqwyk

Pager Inspired Poking System "sqwyk"

# Notes
This is the server implementation for pipsqwyk.

It is in very early development. The eventual goal is to have a client sitting as a tray icon or running in the background and provides users with a notification when another user pages them with an optional short message. Like a pager.

usernames are planned to be written `id/server.tld` eg `DEADBEEF/somewebsite.net`

usernames are u32 in hex, randomly generated at account creation.

`00000000` and `00000001` are reserved for server actions & administrator actions.

# TODO
- client
- federation
- randomly generate root password on first run
- error handling
