"""Which manual Kiwi case each automated check pairs with, by key. See tests/kiwi/."""

KEYSTORE = ("it needs a computer with a working OS key store. Tests (and the ~/central-dev "
            "copy) run without one, so that a real keyring is never touched; there, \"Not now\" "
            "is refused because the saved key needs a PIN.")

SECTIONS = {
    "ve": {
        "run": "Vault Entry manual run",
        "auto": {
            "ve-01": "First run shows Welcome",
            "ve-02": "New vault: name it",
            "ve-03": "New vault: choose location",
            "ve-04": "New vault: vault key is shown and saved",
            "ve-05": "New vault: setup finishes and opens the app",
            "ve-07": "Login security on: reopen asks for the PIN",
            "ve-08": "Wrong PIN is refused",
            "ve-09": "Forgot PIN: the vault key gets you in",
            "ve-10": "I already have a vault key: correct key",
            "ve-11": "I already have a vault key: wrong words",
            "ve-12": "Lost vault key shows the recovery steps",
            "ve-13": "Seeded test vault opens with its data",
        },
        "differs": {
            "ve-03": "the test types the folder; the Browse file dialog is not opened",
            "ve-05": "a PIN is set at \"Add login security\", as a computer without a key store requires",
            "ve-07": "\"reopen\" is a second process started the way main does",
            "ve-09": "the words and new PIN are passed to the screen, not typed key by key",
            "ve-10": "the key is passed to the field, not typed or pasted",
            "ve-13": "makes its own seeded vault; your reset.sh and run.sh scripts are not exercised",
        },
        "manual_only": {"Login security skipped: reopens without asking": KEYSTORE},
    },
}
