// SPDX-License-Identifier: MIT
pragma solidity *;

// A modifier invocation names a library.
library L {}

contract C {
    function f() public L {}
}
