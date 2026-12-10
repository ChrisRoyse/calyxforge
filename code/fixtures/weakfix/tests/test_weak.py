import weakfix


def test_tested():
    assert weakfix.tested(2, 3) == 6
    assert weakfix.tested(0, 3) == 0
    assert weakfix.tested(-1, 4) == -4
