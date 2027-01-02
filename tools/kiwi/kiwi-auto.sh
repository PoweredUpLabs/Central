#!/bin/sh
# See kiwi_auto.py. Uses the Python that has tcms_api (the Kiwi JUnit plugin tool).
exec "$(uv tool dir)/kiwitcms-junit-xml-plugin/bin/python" "$(dirname "$(readlink -f "$0")")/kiwi_auto.py" "$@"
