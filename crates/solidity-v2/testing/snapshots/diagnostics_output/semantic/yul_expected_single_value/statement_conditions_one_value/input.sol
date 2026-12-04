// SPDX-License-Identifier: MIT
pragma solidity *;

// `if`, `switch` and `for` take calls yielding one value.
contract C {
    function f() public pure {
        assembly {
            function one() -> a {}
            if one() {}
            switch one()
            case 0 {}
            for {} one() {} {}
        }
    }
}
