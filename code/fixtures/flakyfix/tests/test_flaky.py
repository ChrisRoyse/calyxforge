import flakyfix


def test_add():
    assert flakyfix.stable_add(2, 3) == 5


def test_coin_is_heads():
    assert flakyfix.coin() == 0
