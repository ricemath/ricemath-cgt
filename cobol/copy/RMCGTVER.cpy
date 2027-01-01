*> CALL STATIC "rm_cgt_version" RETURNING RM-CGT-VERSION-PTR.
*> The result points to library-owned, null-terminated text; do not change it.
01 RM-CGT-VERSION-PTR USAGE POINTER.
