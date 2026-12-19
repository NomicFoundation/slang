// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    // `0 ** -1` is `1 / 0`, a division by zero.
    uint256[0 ** -1 + 1] a;
}
