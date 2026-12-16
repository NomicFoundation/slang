// SPDX-License-Identifier: MIT
pragma solidity *;

// A `pure` function uses `slotnum`, which exists from 0.8.37.
contract C {
    function f() public pure {
        assembly {
            pop(slotnum())
        }
    }
}
