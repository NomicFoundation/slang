// SPDX-License-Identifier: MIT
pragma solidity *;

// A `view` function writes the state through a storage reference.
contract C {
    struct S {
        uint256 member;
        uint256[] items;
    }

    function structMember(S storage s) internal view {
        s.member = 1;
    }

    function nestedElement(S storage s) internal view {
        s.items[0] = 1;
    }

    function mappingElement(mapping(uint256 => uint256) storage map) internal view {
        map[0] = 1;
    }

    function push(uint256[] storage items) internal view {
        items.push(1);
    }

    function pop(uint256[] storage items) internal view {
        items.pop();
    }

    function assignToPushed(uint256[] storage items) internal view {
        items.push() = 1;
    }
}
