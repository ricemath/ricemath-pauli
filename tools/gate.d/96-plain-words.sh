# Gate step: each function page has a distinct text in plain words.
step "function pages: text in plain words"
python3 -I tools/check_plain_words.py
