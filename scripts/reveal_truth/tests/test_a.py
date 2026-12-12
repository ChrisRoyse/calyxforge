import pytest, unittest
from mypkg import f, g

def test_discard():
    f(1)

def test_compare():
    assert f(1) == 2

def test_store_check():
    y = f(2)
    z = 5
    assert y == 3

def test_store_unused():
    y = f(3)

def test_store_used():
    y = f(3)
    print(y)

def test_raised():
    with pytest.raises(ValueError):
        g(-1)

class T(unittest.TestCase):
    def test_ut(self):
        self.assertEqual(g(2), [2])

def test_store_late_check():
    y = f(4)
    w = [1, 2]
    for _ in w:
        pass
    assert y == 5

def test_passed_on():
    print(f(5))

def test_two_calls():
    a = f(1)
    b = f(2)
    assert b == 3
