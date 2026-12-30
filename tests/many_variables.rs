// More variables in a function, a loop, a closure and a method than one instruction of an ARM processor reaches over: there, YJIT
// ends the process when it compiles a call of one, if nothing keeps it from that. (With a Ruby that has YJIT, that is.)
macro_rules! many {
    ($x:expr) => {{
        let v0 = $x.wrapping_mul(3); let v1 = v0.wrapping_mul(5); let v2 = v1.wrapping_mul(7); let v3 = v2.wrapping_mul(9); let v4 = v3.wrapping_mul(11); let v5 = v4.wrapping_mul(13); let v6 = v5.wrapping_mul(15); let v7 = v6.wrapping_mul(17); let v8 = v7.wrapping_mul(19); let v9 = v8.wrapping_mul(21);
        let v10 = v9.wrapping_mul(23); let v11 = v10.wrapping_mul(25); let v12 = v11.wrapping_mul(27); let v13 = v12.wrapping_mul(29); let v14 = v13.wrapping_mul(31); let v15 = v14.wrapping_mul(33); let v16 = v15.wrapping_mul(35); let v17 = v16.wrapping_mul(37); let v18 = v17.wrapping_mul(39); let v19 = v18.wrapping_mul(41);
        let v20 = v19.wrapping_mul(43); let v21 = v20.wrapping_mul(45); let v22 = v21.wrapping_mul(47); let v23 = v22.wrapping_mul(49); let v24 = v23.wrapping_mul(51); let v25 = v24.wrapping_mul(53); let v26 = v25.wrapping_mul(55); let v27 = v26.wrapping_mul(57); let v28 = v27.wrapping_mul(59); let v29 = v28.wrapping_mul(61);
        let v30 = v29.wrapping_mul(63); let v31 = v30.wrapping_mul(65); let v32 = v31.wrapping_mul(67); let v33 = v32.wrapping_mul(69); let v34 = v33.wrapping_mul(71); let v35 = v34.wrapping_mul(73); let v36 = v35.wrapping_mul(75); let v37 = v36.wrapping_mul(77); let v38 = v37.wrapping_mul(79); let v39 = v38.wrapping_mul(81);
        let v40 = v39.wrapping_mul(83); let v41 = v40.wrapping_mul(85); let v42 = v41.wrapping_mul(87); let v43 = v42.wrapping_mul(89); let v44 = v43.wrapping_mul(91); let v45 = v44.wrapping_mul(93); let v46 = v45.wrapping_mul(95); let v47 = v46.wrapping_mul(97); let v48 = v47.wrapping_mul(99); let v49 = v48.wrapping_mul(101);
        let v50 = v49.wrapping_mul(103); let v51 = v50.wrapping_mul(105); let v52 = v51.wrapping_mul(107); let v53 = v52.wrapping_mul(109); let v54 = v53.wrapping_mul(111); let v55 = v54.wrapping_mul(113); let v56 = v55.wrapping_mul(115); let v57 = v56.wrapping_mul(117); let v58 = v57.wrapping_mul(119); let v59 = v58.wrapping_mul(121);
        let v60 = v59.wrapping_mul(123); let v61 = v60.wrapping_mul(125); let v62 = v61.wrapping_mul(127); let v63 = v62.wrapping_mul(129); let v64 = v63.wrapping_mul(131); let v65 = v64.wrapping_mul(133); let v66 = v65.wrapping_mul(135); let v67 = v66.wrapping_mul(137); let v68 = v67.wrapping_mul(139); let v69 = v68.wrapping_mul(141);
        let v70 = v69.wrapping_mul(143); let v71 = v70.wrapping_mul(145); let v72 = v71.wrapping_mul(147); let v73 = v72.wrapping_mul(149); let v74 = v73.wrapping_mul(151); let v75 = v74.wrapping_mul(153); let v76 = v75.wrapping_mul(155); let v77 = v76.wrapping_mul(157); let v78 = v77.wrapping_mul(159); let v79 = v78.wrapping_mul(161);
        let v80 = v79.wrapping_mul(163); let v81 = v80.wrapping_mul(165); let v82 = v81.wrapping_mul(167); let v83 = v82.wrapping_mul(169); let v84 = v83.wrapping_mul(171); let v85 = v84.wrapping_mul(173); let v86 = v85.wrapping_mul(175); let v87 = v86.wrapping_mul(177); let v88 = v87.wrapping_mul(179); let v89 = v88.wrapping_mul(181);
        let v90 = v89.wrapping_mul(183); let v91 = v90.wrapping_mul(185); let v92 = v91.wrapping_mul(187); let v93 = v92.wrapping_mul(189); let v94 = v93.wrapping_mul(191); let v95 = v94.wrapping_mul(193); let v96 = v95.wrapping_mul(195); let v97 = v96.wrapping_mul(197); let v98 = v97.wrapping_mul(199); let v99 = v98.wrapping_mul(201);
        let v100 = v99.wrapping_mul(203); let v101 = v100.wrapping_mul(205); let v102 = v101.wrapping_mul(207); let v103 = v102.wrapping_mul(209); let v104 = v103.wrapping_mul(211); let v105 = v104.wrapping_mul(213); let v106 = v105.wrapping_mul(215); let v107 = v106.wrapping_mul(217); let v108 = v107.wrapping_mul(219); let v109 = v108.wrapping_mul(221);
        let v110 = v109.wrapping_mul(223); let v111 = v110.wrapping_mul(225); let v112 = v111.wrapping_mul(227); let v113 = v112.wrapping_mul(229); let v114 = v113.wrapping_mul(231); let v115 = v114.wrapping_mul(233); let v116 = v115.wrapping_mul(235); let v117 = v116.wrapping_mul(237); let v118 = v117.wrapping_mul(239); let v119 = v118.wrapping_mul(241);
        let v120 = v119.wrapping_mul(243); let v121 = v120.wrapping_mul(245); let v122 = v121.wrapping_mul(247); let v123 = v122.wrapping_mul(249); let v124 = v123.wrapping_mul(251); let v125 = v124.wrapping_mul(253); let v126 = v125.wrapping_mul(255); let v127 = v126.wrapping_mul(257); let v128 = v127.wrapping_mul(259); let v129 = v128.wrapping_mul(261);
        let v130 = v129.wrapping_mul(263); let v131 = v130.wrapping_mul(265); let v132 = v131.wrapping_mul(267); let v133 = v132.wrapping_mul(269); let v134 = v133.wrapping_mul(271); let v135 = v134.wrapping_mul(273); let v136 = v135.wrapping_mul(275); let v137 = v136.wrapping_mul(277); let v138 = v137.wrapping_mul(279); let v139 = v138.wrapping_mul(281);
        let v140 = v139.wrapping_mul(283); let v141 = v140.wrapping_mul(285); let v142 = v141.wrapping_mul(287); let v143 = v142.wrapping_mul(289); let v144 = v143.wrapping_mul(291); let v145 = v144.wrapping_mul(293); let v146 = v145.wrapping_mul(295); let v147 = v146.wrapping_mul(297); let v148 = v147.wrapping_mul(299); let v149 = v148.wrapping_mul(301);
        let v150 = v149.wrapping_mul(303); let v151 = v150.wrapping_mul(305); let v152 = v151.wrapping_mul(307); let v153 = v152.wrapping_mul(309); let v154 = v153.wrapping_mul(311); let v155 = v154.wrapping_mul(313); let v156 = v155.wrapping_mul(315); let v157 = v156.wrapping_mul(317); let v158 = v157.wrapping_mul(319); let v159 = v158.wrapping_mul(321);
        let v160 = v159.wrapping_mul(323); let v161 = v160.wrapping_mul(325); let v162 = v161.wrapping_mul(327); let v163 = v162.wrapping_mul(329); let v164 = v163.wrapping_mul(331); let v165 = v164.wrapping_mul(333); let v166 = v165.wrapping_mul(335); let v167 = v166.wrapping_mul(337); let v168 = v167.wrapping_mul(339); let v169 = v168.wrapping_mul(341);
        let v170 = v169.wrapping_mul(343); let v171 = v170.wrapping_mul(345); let v172 = v171.wrapping_mul(347); let v173 = v172.wrapping_mul(349); let v174 = v173.wrapping_mul(351); let v175 = v174.wrapping_mul(353); let v176 = v175.wrapping_mul(355); let v177 = v176.wrapping_mul(357); let v178 = v177.wrapping_mul(359); let v179 = v178.wrapping_mul(361);
        let v180 = v179.wrapping_mul(363); let v181 = v180.wrapping_mul(365); let v182 = v181.wrapping_mul(367); let v183 = v182.wrapping_mul(369); let v184 = v183.wrapping_mul(371); let v185 = v184.wrapping_mul(373); let v186 = v185.wrapping_mul(375); let v187 = v186.wrapping_mul(377); let v188 = v187.wrapping_mul(379); let v189 = v188.wrapping_mul(381);
        let v190 = v189.wrapping_mul(383); let v191 = v190.wrapping_mul(385); let v192 = v191.wrapping_mul(387); let v193 = v192.wrapping_mul(389); let v194 = v193.wrapping_mul(391); let v195 = v194.wrapping_mul(393); let v196 = v195.wrapping_mul(395); let v197 = v196.wrapping_mul(397); let v198 = v197.wrapping_mul(399); let v199 = v198.wrapping_mul(401);
        let v200 = v199.wrapping_mul(403); let v201 = v200.wrapping_mul(405); let v202 = v201.wrapping_mul(407); let v203 = v202.wrapping_mul(409); let v204 = v203.wrapping_mul(411); let v205 = v204.wrapping_mul(413); let v206 = v205.wrapping_mul(415); let v207 = v206.wrapping_mul(417); let v208 = v207.wrapping_mul(419); let v209 = v208.wrapping_mul(421);
        let v210 = v209.wrapping_mul(423); let v211 = v210.wrapping_mul(425); let v212 = v211.wrapping_mul(427); let v213 = v212.wrapping_mul(429); let v214 = v213.wrapping_mul(431); let v215 = v214.wrapping_mul(433); let v216 = v215.wrapping_mul(435); let v217 = v216.wrapping_mul(437); let v218 = v217.wrapping_mul(439); let v219 = v218.wrapping_mul(441);
        let v220 = v219.wrapping_mul(443); let v221 = v220.wrapping_mul(445); let v222 = v221.wrapping_mul(447); let v223 = v222.wrapping_mul(449); let v224 = v223.wrapping_mul(451); let v225 = v224.wrapping_mul(453); let v226 = v225.wrapping_mul(455); let v227 = v226.wrapping_mul(457); let v228 = v227.wrapping_mul(459); let v229 = v228.wrapping_mul(461);
        let v230 = v229.wrapping_mul(463); let v231 = v230.wrapping_mul(465); let v232 = v231.wrapping_mul(467); let v233 = v232.wrapping_mul(469); let v234 = v233.wrapping_mul(471); let v235 = v234.wrapping_mul(473); let v236 = v235.wrapping_mul(475); let v237 = v236.wrapping_mul(477); let v238 = v237.wrapping_mul(479); let v239 = v238.wrapping_mul(481);
        let v240 = v239.wrapping_mul(483); let v241 = v240.wrapping_mul(485); let v242 = v241.wrapping_mul(487); let v243 = v242.wrapping_mul(489); let v244 = v243.wrapping_mul(491); let v245 = v244.wrapping_mul(493); let v246 = v245.wrapping_mul(495); let v247 = v246.wrapping_mul(497); let v248 = v247.wrapping_mul(499); let v249 = v248.wrapping_mul(501);
        let v250 = v249.wrapping_mul(503); let v251 = v250.wrapping_mul(505); let v252 = v251.wrapping_mul(507); let v253 = v252.wrapping_mul(509); let v254 = v253.wrapping_mul(511); let v255 = v254.wrapping_mul(513); let v256 = v255.wrapping_mul(515); let v257 = v256.wrapping_mul(517); let v258 = v257.wrapping_mul(519); let v259 = v258.wrapping_mul(521);
        let v260 = v259.wrapping_mul(523); let v261 = v260.wrapping_mul(525); let v262 = v261.wrapping_mul(527); let v263 = v262.wrapping_mul(529); let v264 = v263.wrapping_mul(531); let v265 = v264.wrapping_mul(533); let v266 = v265.wrapping_mul(535); let v267 = v266.wrapping_mul(537); let v268 = v267.wrapping_mul(539); let v269 = v268.wrapping_mul(541);
        let v270 = v269.wrapping_mul(543); let v271 = v270.wrapping_mul(545); let v272 = v271.wrapping_mul(547); let v273 = v272.wrapping_mul(549); let v274 = v273.wrapping_mul(551); let v275 = v274.wrapping_mul(553); let v276 = v275.wrapping_mul(555); let v277 = v276.wrapping_mul(557); let v278 = v277.wrapping_mul(559); let v279 = v278.wrapping_mul(561);
        let v280 = v279.wrapping_mul(563); let v281 = v280.wrapping_mul(565); let v282 = v281.wrapping_mul(567); let v283 = v282.wrapping_mul(569); let v284 = v283.wrapping_mul(571); let v285 = v284.wrapping_mul(573); let v286 = v285.wrapping_mul(575); let v287 = v286.wrapping_mul(577); let v288 = v287.wrapping_mul(579); let v289 = v288.wrapping_mul(581);
        let v290 = v289.wrapping_mul(583); let v291 = v290.wrapping_mul(585); let v292 = v291.wrapping_mul(587); let v293 = v292.wrapping_mul(589); let v294 = v293.wrapping_mul(591); let v295 = v294.wrapping_mul(593); let v296 = v295.wrapping_mul(595); let v297 = v296.wrapping_mul(597); let v298 = v297.wrapping_mul(599); let v299 = v298.wrapping_mul(601);
        let v300 = v299.wrapping_mul(603); let v301 = v300.wrapping_mul(605); let v302 = v301.wrapping_mul(607); let v303 = v302.wrapping_mul(609); let v304 = v303.wrapping_mul(611); let v305 = v304.wrapping_mul(613); let v306 = v305.wrapping_mul(615); let v307 = v306.wrapping_mul(617); let v308 = v307.wrapping_mul(619); let v309 = v308.wrapping_mul(621);
        let v310 = v309.wrapping_mul(623); let v311 = v310.wrapping_mul(625); let v312 = v311.wrapping_mul(627); let v313 = v312.wrapping_mul(629); let v314 = v313.wrapping_mul(631); let v315 = v314.wrapping_mul(633); let v316 = v315.wrapping_mul(635); let v317 = v316.wrapping_mul(637); let v318 = v317.wrapping_mul(639); let v319 = v318.wrapping_mul(641);
        let v320 = v319.wrapping_mul(643); let v321 = v320.wrapping_mul(645); let v322 = v321.wrapping_mul(647); let v323 = v322.wrapping_mul(649); let v324 = v323.wrapping_mul(651); let v325 = v324.wrapping_mul(653); let v326 = v325.wrapping_mul(655); let v327 = v326.wrapping_mul(657); let v328 = v327.wrapping_mul(659); let v329 = v328.wrapping_mul(661);
        let v330 = v329.wrapping_mul(663); let v331 = v330.wrapping_mul(665); let v332 = v331.wrapping_mul(667); let v333 = v332.wrapping_mul(669); let v334 = v333.wrapping_mul(671); let v335 = v334.wrapping_mul(673); let v336 = v335.wrapping_mul(675); let v337 = v336.wrapping_mul(677); let v338 = v337.wrapping_mul(679); let v339 = v338.wrapping_mul(681);
        let v340 = v339.wrapping_mul(683); let v341 = v340.wrapping_mul(685); let v342 = v341.wrapping_mul(687); let v343 = v342.wrapping_mul(689); let v344 = v343.wrapping_mul(691); let v345 = v344.wrapping_mul(693); let v346 = v345.wrapping_mul(695); let v347 = v346.wrapping_mul(697); let v348 = v347.wrapping_mul(699); let v349 = v348.wrapping_mul(701);
        let v350 = v349.wrapping_mul(703); let v351 = v350.wrapping_mul(705); let v352 = v351.wrapping_mul(707); let v353 = v352.wrapping_mul(709); let v354 = v353.wrapping_mul(711); let v355 = v354.wrapping_mul(713); let v356 = v355.wrapping_mul(715); let v357 = v356.wrapping_mul(717); let v358 = v357.wrapping_mul(719); let v359 = v358.wrapping_mul(721);
        let v360 = v359.wrapping_mul(723); let v361 = v360.wrapping_mul(725); let v362 = v361.wrapping_mul(727); let v363 = v362.wrapping_mul(729); let v364 = v363.wrapping_mul(731); let v365 = v364.wrapping_mul(733); let v366 = v365.wrapping_mul(735); let v367 = v366.wrapping_mul(737); let v368 = v367.wrapping_mul(739); let v369 = v368.wrapping_mul(741);
        let v370 = v369.wrapping_mul(743); let v371 = v370.wrapping_mul(745); let v372 = v371.wrapping_mul(747); let v373 = v372.wrapping_mul(749); let v374 = v373.wrapping_mul(751); let v375 = v374.wrapping_mul(753); let v376 = v375.wrapping_mul(755); let v377 = v376.wrapping_mul(757); let v378 = v377.wrapping_mul(759); let v379 = v378.wrapping_mul(761);
        let v380 = v379.wrapping_mul(763); let v381 = v380.wrapping_mul(765); let v382 = v381.wrapping_mul(767); let v383 = v382.wrapping_mul(769); let v384 = v383.wrapping_mul(771); let v385 = v384.wrapping_mul(773); let v386 = v385.wrapping_mul(775); let v387 = v386.wrapping_mul(777); let v388 = v387.wrapping_mul(779); let v389 = v388.wrapping_mul(781);
        let v390 = v389.wrapping_mul(783); let v391 = v390.wrapping_mul(785); let v392 = v391.wrapping_mul(787); let v393 = v392.wrapping_mul(789); let v394 = v393.wrapping_mul(791); let v395 = v394.wrapping_mul(793); let v396 = v395.wrapping_mul(795); let v397 = v396.wrapping_mul(797); let v398 = v397.wrapping_mul(799); let v399 = v398.wrapping_mul(801);
        let v400 = v399.wrapping_mul(803); let v401 = v400.wrapping_mul(805); let v402 = v401.wrapping_mul(807); let v403 = v402.wrapping_mul(809); let v404 = v403.wrapping_mul(811); let v405 = v404.wrapping_mul(813); let v406 = v405.wrapping_mul(815); let v407 = v406.wrapping_mul(817); let v408 = v407.wrapping_mul(819); let v409 = v408.wrapping_mul(821);
        let v410 = v409.wrapping_mul(823); let v411 = v410.wrapping_mul(825); let v412 = v411.wrapping_mul(827); let v413 = v412.wrapping_mul(829); let v414 = v413.wrapping_mul(831); let v415 = v414.wrapping_mul(833); let v416 = v415.wrapping_mul(835); let v417 = v416.wrapping_mul(837); let v418 = v417.wrapping_mul(839); let v419 = v418.wrapping_mul(841);
        let v420 = v419.wrapping_mul(843); let v421 = v420.wrapping_mul(845); let v422 = v421.wrapping_mul(847); let v423 = v422.wrapping_mul(849); let v424 = v423.wrapping_mul(851); let v425 = v424.wrapping_mul(853); let v426 = v425.wrapping_mul(855); let v427 = v426.wrapping_mul(857); let v428 = v427.wrapping_mul(859); let v429 = v428.wrapping_mul(861);
        let v430 = v429.wrapping_mul(863); let v431 = v430.wrapping_mul(865); let v432 = v431.wrapping_mul(867); let v433 = v432.wrapping_mul(869); let v434 = v433.wrapping_mul(871); let v435 = v434.wrapping_mul(873); let v436 = v435.wrapping_mul(875); let v437 = v436.wrapping_mul(877); let v438 = v437.wrapping_mul(879); let v439 = v438.wrapping_mul(881);
        let v440 = v439.wrapping_mul(883); let v441 = v440.wrapping_mul(885); let v442 = v441.wrapping_mul(887); let v443 = v442.wrapping_mul(889); let v444 = v443.wrapping_mul(891); let v445 = v444.wrapping_mul(893); let v446 = v445.wrapping_mul(895); let v447 = v446.wrapping_mul(897); let v448 = v447.wrapping_mul(899); let v449 = v448.wrapping_mul(901);
        let v450 = v449.wrapping_mul(903); let v451 = v450.wrapping_mul(905); let v452 = v451.wrapping_mul(907); let v453 = v452.wrapping_mul(909); let v454 = v453.wrapping_mul(911); let v455 = v454.wrapping_mul(913); let v456 = v455.wrapping_mul(915); let v457 = v456.wrapping_mul(917); let v458 = v457.wrapping_mul(919); let v459 = v458.wrapping_mul(921);
        let v460 = v459.wrapping_mul(923); let v461 = v460.wrapping_mul(925); let v462 = v461.wrapping_mul(927); let v463 = v462.wrapping_mul(929); let v464 = v463.wrapping_mul(931); let v465 = v464.wrapping_mul(933); let v466 = v465.wrapping_mul(935); let v467 = v466.wrapping_mul(937); let v468 = v467.wrapping_mul(939); let v469 = v468.wrapping_mul(941);
        let v470 = v469.wrapping_mul(943); let v471 = v470.wrapping_mul(945); let v472 = v471.wrapping_mul(947); let v473 = v472.wrapping_mul(949); let v474 = v473.wrapping_mul(951); let v475 = v474.wrapping_mul(953); let v476 = v475.wrapping_mul(955); let v477 = v476.wrapping_mul(957); let v478 = v477.wrapping_mul(959); let v479 = v478.wrapping_mul(961);
        let v480 = v479.wrapping_mul(963); let v481 = v480.wrapping_mul(965); let v482 = v481.wrapping_mul(967); let v483 = v482.wrapping_mul(969); let v484 = v483.wrapping_mul(971); let v485 = v484.wrapping_mul(973); let v486 = v485.wrapping_mul(975); let v487 = v486.wrapping_mul(977); let v488 = v487.wrapping_mul(979); let v489 = v488.wrapping_mul(981);
        let v490 = v489.wrapping_mul(983); let v491 = v490.wrapping_mul(985); let v492 = v491.wrapping_mul(987); let v493 = v492.wrapping_mul(989); let v494 = v493.wrapping_mul(991); let v495 = v494.wrapping_mul(993); let v496 = v495.wrapping_mul(995); let v497 = v496.wrapping_mul(997); let v498 = v497.wrapping_mul(999); let v499 = v498.wrapping_mul(1001);
        let v500 = v499.wrapping_mul(1003); let v501 = v500.wrapping_mul(1005); let v502 = v501.wrapping_mul(1007); let v503 = v502.wrapping_mul(1009); let v504 = v503.wrapping_mul(1011); let v505 = v504.wrapping_mul(1013); let v506 = v505.wrapping_mul(1015); let v507 = v506.wrapping_mul(1017); let v508 = v507.wrapping_mul(1019); let v509 = v508.wrapping_mul(1021);
        let v510 = v509.wrapping_mul(1023); let v511 = v510.wrapping_mul(1025); let v512 = v511.wrapping_mul(1027); let v513 = v512.wrapping_mul(1029); let v514 = v513.wrapping_mul(1031); let v515 = v514.wrapping_mul(1033); let v516 = v515.wrapping_mul(1035); let v517 = v516.wrapping_mul(1037); let v518 = v517.wrapping_mul(1039); let v519 = v518.wrapping_mul(1041);
        v0 ^ v40 ^ v80 ^ v120 ^ v160 ^ v200 ^ v240 ^ v280 ^ v320 ^ v360 ^ v400 ^ v440 ^ v480
    }};
}

struct Tally {
    sum: u32,
}

impl Tally {
    fn add(&mut self, x: u32) {
        self.sum ^= many!(x);
    }
}

struct Loud<'a>(&'a mut u32);

impl Drop for Loud<'_> {
    fn drop(&mut self) {
        *self.0 += 1;
    }
}

fn plain(x: u32) -> u32 {
    many!(x)
}

fn dropping(x: u32, count: &mut u32) -> u32 {
    let _loud = Loud(count);
    many!(x + 1)
}

fn looping(from: u32) -> u32 {
    let mut all = 0;
    for x in from..from + 3 {
        all ^= many!(x);
    }
    all
}

fn call(f: &dyn Fn(u32) -> u32, x: u32) -> u32 {
    f(x)
}

fn main() {
    let mut tally = Tally { sum: 0 };
    let mut count = 0;
    let closure = |x: u32| many!(x + 2);
    let mut all = 0u32;
    for i in 0..60 {
        all = all.rotate_left(5) ^ plain(i) ^ dropping(i, &mut count) ^ looping(i) ^ closure(i) ^ call(&closure, i + 1);
        tally.add(i);
    }
    println!("{} {} {}", all, tally.sum, count);
}
