// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    function f() internal {}

    function t(bool b, function() internal fp) internal {
        (b ? [f] : [fp])[0]();
    }
}
