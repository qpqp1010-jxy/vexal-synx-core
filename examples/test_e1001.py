def test_e1001():
    import subprocess
    print("Testing E1001...")
    result = subprocess.run(["target/release/synx-front.exe", "examples/test_invalid_utf8.synx"], capture_output=True, text=True)
    print(f"exit={result.returncode}")
    print(result.stdout)
    print(result.stderr)

test_e1001()
