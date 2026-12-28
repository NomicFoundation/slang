// SPDX-License-Identifier: MIT
pragma solidity *;

// `if` conditions are calls yielding no value and two values.
contract C {
    function f() public pure {
        assembly {
            function none() {}
            function two() -> a, b {}
            if none() {}
            if two() {}
        }
    }
}
