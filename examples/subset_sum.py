"""DP over target values, not over the bit length of the target."""
from itertools import product

def reachable(values, target):
    if not 0 <= target <= 127 or any(x < 0 for x in values):
        raise ValueError("use nonnegative items and a target in 0..127")
    bits = 1
    mask = (1 << (target + 1)) - 1
    for value in values:
        if value <= target:
            bits = (bits | bits << value) & mask
    return bool(bits & (1 << target))

if __name__ == "__main__":
    for values in product(range(5), repeat=4):
        expected = {sum(x for i, x in enumerate(values) if chosen & (1 << i))
                    for chosen in range(16)}
        for target in range(25):
            assert reachable(values, target) == (target in expected)
    assert reachable([64, 63, 1000], 127)
    assert not reachable([64, 64, 1000], 127)
    assert not reachable([3], 6)
    print("15625 exhaustive small queries plus 3 boundary/reuse checks")
