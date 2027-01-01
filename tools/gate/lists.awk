/^ +- "[^"]+"$/ || /^ +(XFAIL\/)?[a-z0-9]+(_[a-z0-9]+)+$/ { print list $0; next }
{ list = $0; print }
