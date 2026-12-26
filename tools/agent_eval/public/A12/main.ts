function cost(balance: int): int
    requires balance >= 100;
    ensures result == balance - 100;
    ensures result >= 0;
{
    return balance - 100;
}
