#!/system/bin/sh
# Run locally on Android. No wake lock, no system setting changes.
set -u
duration=${1:-7200}
interval=${2:-60}
now() { cut -d. -f1 /proc/uptime; }
battery() {
    dumpsys battery | awk '/powered: true/{p=1} /Charge counter:/{q=$3} /^  level:/{l=$2} /^  temperature:/{t=$2} END{print p+0,q+0,l+0,t+0}'
}
sample() {
    set -- $(battery)
    perf=$(dumpsys activity service app.kabewe.engine/.Walls | awk '/mVisible=/{v=$1} /KabePerf t=/{line=$0} END{print v,line}')
    mem=$(dumpsys meminfo app.kabewe.engine | awk '/TOTAL PSS:/{print $3;exit}')
    echo "$(date +%s) $(now) $1 $2 $3 $4 ${mem:-NA} $perf"
}
echo '# epoch uptime powered charge_uAh level temp_dC pss_KiB wallpaper'
sample
[ "$duration" -gt 0 ] || exit 0
until_time=$(( $(now)+1800 ))
while [ "$(battery | cut -d" " -f1)" = 1 ]; do
    if [ "$(now)" -ge "$until_time" ]; then echo '# unplug timeout'; exit 1; fi
    sleep 2
done
echo '# unplugged'
start=$(now)
while :; do
    sample
    set -- $(battery)
    if [ "$1" = 1 ]; then echo '# reconnected'; break; fi
    if [ "$3" -le 20 ]; then echo '# low battery'; break; fi
    if [ $(( $(now)-start )) -ge "$duration" ]; then echo '# complete'; break; fi
    sleep "$interval"
done
