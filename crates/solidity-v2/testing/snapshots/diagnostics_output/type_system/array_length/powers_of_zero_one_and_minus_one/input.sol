// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    // Zero, one and minus one raise to any exponent, negative or beyond 32
    // bits, so `0 ** -1` is zero.
    uint256[0 ** -1 + 1] a;
    uint256[0 ** 4294967296 + 1] b;
    uint256[1 ** 4294967296] c;
    uint256[(-1) ** 4294967296] d;
}
