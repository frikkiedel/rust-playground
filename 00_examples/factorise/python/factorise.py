from math import prod
from time import perf_counter


def factorise(num):
    divider = 2
    factors = []
    limit = num

    product = 0

    while product < limit:
        if num % divider == 0:
            num //= divider
            factors.append(divider)
        else:
            divider += 1
        product = prod(factors)

    if len(factors) == 0 and limit != 1:
        factors.append(limit)

    return factors


start = perf_counter()

num = 6000851475641651143
factors = factorise(num)

elapsed = perf_counter() - start

print(factors)
print(elapsed)