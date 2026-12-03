// SPDX-License-Identifier: MIT
pragma solidity *;

// `for` conditions are calls yielding no value and two values.
contract C {
    function f() public pure {
        assembly {
            function none() {}
            function two() -> a, b {}
            for {} none() {} {}
            for {} two() {} {}
        }
    }
}
