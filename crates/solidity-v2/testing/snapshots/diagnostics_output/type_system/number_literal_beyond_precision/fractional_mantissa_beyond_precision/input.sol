// SPDX-License-Identifier: MIT
pragma solidity *;

// A fractional mantissa is held to the limit in its reduced form: one more
// digit takes this one past 4096 bits.

function f() pure {
    uint256 a;
    a = 134562324532464.234452335168163517E1200 / 134562324532464.234452335168163517E1200;
    a = 134562324532464.2344523351681635177E1200;
}
