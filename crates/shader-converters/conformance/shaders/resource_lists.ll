; A program whose resource list holds views no compiler writes: a register below zero, one past 32 bits, range sizes
; of zero, below zero and past 32 bits, a size that is no integer, a node too short, a range of two billion
; registers, and a view whose element type follows a stride of zero in its properties. dxc's library assembles it
; (`IDxcAssembler`) with the list named `dx.resourcez`, as it refuses such a list; the name's last letter is then put
; right in the container.
target datalayout = "e-m:e-p:32:32-i1:32-i8:32-i16:32-i32:32-i64:64-f16:32-f32:32-f64:64-n8:16:32:64"
target triple = "dxil-ms-dx"

%"class.Texture2D<vector<float, 4> >" = type { <4 x float>, i32 }

define void @lists() {
  ret void
}

!dx.version = !{!1}
!dx.valver = !{!2}
!dx.shaderModel = !{!3}
!dx.entryPoints = !{!4}
!dx.resourcez = !{!7}

!1 = !{i32 1, i32 0}
!2 = !{i32 1, i32 9}
!3 = !{!"cs", i32 6, i32 0}
!4 = !{void ()* @lists, !"lists", null, null, !5}
!5 = !{i32 4, !6}
!6 = !{i32 1, i32 1, i32 1}
!7 = !{!8, !9, null, null}
!8 = !{!10, !11, !12, !13, !14, !15, !16, !17, !18}
!9 = !{!19, !21}
!10 = !{i32 0, %"class.Texture2D<vector<float, 4> >"* undef, !"", i32 0, i32 5, i32 3, i32 2, i32 0, !20}
!11 = !{i32 1, %"class.Texture2D<vector<float, 4> >"* undef, !"", i32 1, i32 20, i32 0, i32 2, i32 0, !20}
!12 = !{i32 2, %"class.Texture2D<vector<float, 4> >"* undef, !"", i32 2, i32 -5, i32 1, i32 2, i32 0, !20}
!13 = !{i32 3, %"class.Texture2D<vector<float, 4> >"* undef, !"", i32 3, i64 4294967305, i32 1, i32 2, i32 0, !20}
!14 = !{i32 4, %"class.Texture2D<vector<float, 4> >"* undef, !"", i32 4, i32 40, i32 -7, i32 2, i32 0, !20}
!15 = !{i32 5, %"class.Texture2D<vector<float, 4> >"* undef, !"", i32 5, i32 50, i64 4294967299, i32 2, i32 0, !20}
!16 = !{i32 6, %"class.Texture2D<vector<float, 4> >"* undef, !"", i32 6, i32 60, !"", i32 2, i32 0, !20}
!17 = !{i32 7, %"class.Texture2D<vector<float, 4> >"* undef, !"", i32 7, i32 70}
!18 = !{i32 8, %"class.Texture2D<vector<float, 4> >"* undef, !"", i32 8, i32 80, i32 2000000000, i32 2, i32 0}
!19 = !{i32 0, %"class.Texture2D<vector<float, 4> >"* undef, !"", i32 0, i32 1, i32 1, i32 2, i1 false, i1 false, i1 false, !20}
!20 = !{i32 0, i32 9}
!21 = !{i32 1, %"class.Texture2D<vector<float, 4> >"* undef, !"", i32 1, i32 2, i32 1, i32 2, i1 false, i1 false, i1 false, !22}
!22 = !{i32 1, i32 0, i32 0, i32 5}
