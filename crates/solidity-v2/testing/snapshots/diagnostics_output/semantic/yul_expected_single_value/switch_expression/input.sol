// SPDX-License-Identifier: MIT
pragma solidity *;

// `switch` expressions are calls yielding no value and two values.
contract C {
    function f() public pure {
        assembly {
            function none() {}
            function two() -> a, b {}
            switch none()
            case 0 {}
            switch two()
            case 0 {}
        }
    }
}
