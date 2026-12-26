def check_e1001():
    import subprocess
    result = subprocess.run(".\\target\\release\\synx-front.exe", args=["examples\\test_invalid_utf8.synx"], capture_output=True, text=True)
    print("exit:", result.returncode)
    print("out:", result.stdout)
    print("err:", result.stderr)

check_e1001()
