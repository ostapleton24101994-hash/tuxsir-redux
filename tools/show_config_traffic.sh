#!/bin/sh
# Show config-channel traffic in a usbmon capture, hiding baseline noise
# (heartbeat 0F F2 and the 0x12 state stream).
# Usage: tools/show_config_traffic.sh captures/NNN_name.pcapng
# tshark reads via stdin because Ubuntu's AppArmor profile blocks it from opening files under ~/Documents.
f="$1"
tshark -r - -Y '(usb.endpoint_address==0x04 && usb.urb_type==83) || (usb.endpoint_address==0x84 && usb.urb_type==67)' \
  -T fields -e frame.time_relative -e usb.endpoint_address -e usb.capdata -e usbhid.data < "$f" 2>/dev/null |
awk -F'\t' '{d=($3!="")?$3:$4; if (d ~ /^0ff2/ || d ~ /^12/) next;
  dir=($2=="0x04")?"PC->pad":"pad->PC"; printf "%10.3f  %-7s  %s\n", $1, dir, d}'
