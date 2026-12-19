// SPDX-License-Identifier: MIT
pragma solidity *;

// A public library function reached through its library is called by a
// delegate call, which no function type can be named for.

library L {
    function g() public {}
}

contract C {
    function f() public pure {
        [L.g];
    }
}
