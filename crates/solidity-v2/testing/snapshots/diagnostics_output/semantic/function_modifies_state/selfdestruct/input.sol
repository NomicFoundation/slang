// SPDX-License-Identifier: MIT
pragma solidity *;

// A `view` function destroys its contract.
contract C {
    function f(address payable a) public view {
        selfdestruct(a);
    }
}
