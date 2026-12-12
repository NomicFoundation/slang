// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    function f() public {
        suicide(payable(0x0000000000000000000000000000000000000001));
    }
}
