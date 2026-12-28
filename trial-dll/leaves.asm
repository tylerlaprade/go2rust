.code
backward_leaf PROC
    std
    mov dword ptr [rcx+16], 1
    cld
    ret
backward_leaf ENDP
pushed_leaf PROC
    push rbx
    mov dword ptr [rcx+16], 1
    pop rbx
    ret
pushed_leaf ENDP
END
