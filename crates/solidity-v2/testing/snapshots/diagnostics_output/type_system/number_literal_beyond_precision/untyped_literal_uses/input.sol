// SPDX-License-Identifier: MIT
pragma solidity *;

// An invalid literal is left without a type, so each use reports only that it
// is invalid, rather than piling up conversion or overload errors.

function take(uint256 value) pure returns (uint256) {
    return value;
}

function take(int256 value) pure returns (int256) {
    return value;
}

function f() pure returns (uint256) {
    uint256 x = 1e1234;
    x = 1e1234 + 1;
    take(1e1234);
    return 1e1234;
}
