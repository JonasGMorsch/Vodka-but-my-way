# 12/26: runs a command at Idle priority. usage: bash idle.sh <command...>
exec nice -n 19 "$@"
