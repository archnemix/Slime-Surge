class_name JGLevelDefinitions
extends RefCounted
## Authored layout1391 frames 2-16, from domains/world/data/levels.json.
## New rows retain original display traversal and constructor values.
## Constant dictionaries are read-only; live gameplay objects belong to World.

const LEVELS: Dictionary = {
	"l1": {
		"id": "l1", "layout_id": 1391, "layout_frame": 2, "layout_label": "l1",
		"background_id": 559, "bonus_disabled": true,
		"tutorial_script": "res://src/modules/tutorial/first_level_tutorial.gd",
		"tutorial": {"root_id": 612, "actions_id": 609, "text_id": 611, "actor_id": 586,
			"actions_frames": 3, "text_frames": 1, "x": -44.8, "y": 336.15},
		"buildings": [
			{"depth": 106, "x": 528.7, "y": 212.0, "type": &"barracks", "level": 0,
				"population": 10, "color": 11796480, "capacity": 10, "production_rate": 0.4,
				"speed": 50.0, "defense": 1.0, "marker_id": 561},
			{"depth": 110, "x": 246.2, "y": 212.0, "type": &"barracks", "level": 2,
				"population": 20, "color": 29153, "capacity": 30, "production_rate": 1.2,
				"speed": 50.0, "defense": 1.0, "marker_id": 561},
		],
	},
	"l2": {
		"id": "l2", "layout_id": 1391, "layout_frame": 3, "layout_label": "l2",
		"background_id": 619, "bonus_disabled": true,
		"tutorial_script": "res://src/modules/tutorial/second_level_tutorial.gd",
		"tutorial": {"root_id": 683, "actions_id": 674, "text_id": 682, "actor_id": 586,
			"actions_frames": 8, "text_frames": 2, "bad_frame": 7, "good_frame": 8,
			"x": -44.8, "y": 336.15},
		"buildings": [
			{"depth": 98, "x": 231.85, "y": 296.15, "type": &"barracks", "level": 2,
				"population": 4, "color": 6710886, "capacity": 30, "production_rate": 1.2,
				"speed": 50.0, "defense": 1.0, "marker_id": 561},
			{"depth": 102, "x": 568.35, "y": 212.15, "type": &"barracks", "level": 1,
				"population": 10, "color": 11796480, "capacity": 20, "production_rate": 0.8,
				"speed": 50.0, "defense": 1.0, "marker_id": 561},
			{"depth": 106, "x": 231.85, "y": 126.65, "type": &"barracks", "level": 0,
				"population": 10, "color": 29153, "capacity": 10, "production_rate": 0.4,
				"speed": 50.0, "defense": 1.0, "marker_id": 561},
		],
	},
	"l3": {
		"id": "l3",
		"layout_id": 1391,
		"layout_frame": 4,
		"layout_label": "l3",
		"scene_key": "third_level",
		"background_id": 689,
		"bonus_disabled": true,
		"tutorial_script": "res://src/modules/tutorial/third_level_tutorial.gd",
		"tutorial": {
			"root_id": 779,
			"actions_id": 768,
			"text_id": 778,
			"actor_id": 586,
			"actions_frames": 10,
			"text_frames": 2,
			"bad_frame": 9,
			"good_frame": 10,
			"x": -44.8,
			"y": 336.15
		},
		"ai_markers": [],
		"buildings": [
			{
				"depth": 112,
				"x": 568.35,
				"y": 212.15,
				"type": "barracks",
				"level": 1,
				"population": 50,
				"color": 11796480,
				"marker_id": 561
			},
			{
				"depth": 116,
				"x": 231.85,
				"y": 212.15,
				"type": "barracks",
				"level": 0,
				"population": 0,
				"color": 29153,
				"marker_id": 561
			}
		]
	},
	"l4": {
		"id": "l4",
		"layout_id": 1391,
		"layout_frame": 5,
		"layout_label": "l4",
		"scene_key": "fourth_level",
		"background_id": 796,
		"bonus_disabled": true,
		"tutorial_script": "res://src/modules/tutorial/fourth_level_tutorial.gd",
		"tutorial": {
			"root_id": 801,
			"actions_id": 800,
			"text_id": 0,
			"actor_id": 0,
			"actions_frames": 1,
			"text_frames": 0,
			"x": 0.0,
			"y": 0.0
		},
		"ai_markers": [
			{
				"color": 11796480,
				"strategy": "easy",
				"marker_id": 798,
				"depth": 227
			}
		],
		"buildings": [
			{
				"depth": 199,
				"x": 683.7,
				"y": 436.5,
				"type": "barracks",
				"level": 1,
				"population": 15,
				"color": 11796480,
				"marker_id": 561
			},
			{
				"depth": 203,
				"x": 117.2,
				"y": 140.55,
				"type": "barracks",
				"level": 2,
				"population": 10,
				"color": 29153,
				"marker_id": 561
			},
			{
				"depth": 207,
				"x": 289.45,
				"y": 112.55,
				"type": "barracks",
				"level": 0,
				"population": 5,
				"color": 6710886,
				"marker_id": 561
			},
			{
				"depth": 211,
				"x": 511.45,
				"y": 468.95,
				"type": "barracks",
				"level": 0,
				"population": 5,
				"color": 6710886,
				"marker_id": 561
			},
			{
				"depth": 215,
				"x": 617.45,
				"y": 290.75,
				"type": "barracks",
				"level": 0,
				"population": 5,
				"color": 6710886,
				"marker_id": 561
			},
			{
				"depth": 219,
				"x": 187.5,
				"y": 290.75,
				"type": "barracks",
				"level": 0,
				"population": 5,
				"color": 6710886,
				"marker_id": 561
			},
			{
				"depth": 223,
				"x": 400.45,
				"y": 290.8,
				"type": "barracks",
				"level": 0,
				"population": 15,
				"color": 6710886,
				"marker_id": 561
			}
		]
	},
	"l5": {
		"id": "l5",
		"layout_id": 1391,
		"layout_frame": 6,
		"layout_label": "l5",
		"scene_key": "fifth_level",
		"background_id": 807,
		"bonus_disabled": true,
		"tutorial_script": "res://src/modules/tutorial/fifth_level_tutorial.gd",
		"tutorial": {
			"root_id": 851,
			"actions_id": 850,
			"text_id": 823,
			"actor_id": 586,
			"actions_frames": 2,
			"text_frames": 1,
			"x": -44.8,
			"y": 336.15
		},
		"ai_markers": [],
		"buildings": [
			{
				"depth": 95,
				"x": 251.85,
				"y": 227.05,
				"type": "barracks",
				"level": 4,
				"population": 15,
				"color": 29153,
				"marker_id": 561
			},
			{
				"depth": 99,
				"x": 548.35,
				"y": 227.05,
				"type": "fort",
				"level": 2,
				"population": 20,
				"color": 11796480,
				"marker_id": 561
			}
		]
	},
	"l6": {
		"id": "l6",
		"layout_id": 1391,
		"layout_frame": 7,
		"layout_label": "l6",
		"scene_key": "sixth_level",
		"background_id": 861,
		"bonus_disabled": false,
		"tutorial_script": "",
		"tutorial": {},
		"ai_markers": [
			{
				"color": 11796480,
				"strategy": "easy",
				"marker_id": 798,
				"depth": 231
			}
		],
		"buildings": [
			{
				"depth": 143,
				"x": 660.7,
				"y": 110.55,
				"type": "barracks",
				"level": 2,
				"population": 20,
				"color": 11796480,
				"marker_id": 561
			},
			{
				"depth": 147,
				"x": 118.2,
				"y": 486.55,
				"type": "barracks",
				"level": 4,
				"population": 20,
				"color": 29153,
				"marker_id": 561
			},
			{
				"depth": 151,
				"x": 641.45,
				"y": 291.55,
				"type": "barracks",
				"level": 0,
				"population": 5,
				"color": 6710886,
				"marker_id": 561
			},
			{
				"depth": 155,
				"x": 172.45,
				"y": 327.5,
				"type": "fort",
				"level": 2,
				"population": 2,
				"color": 6710886,
				"marker_id": 561
			},
			{
				"depth": 159,
				"x": 401.45,
				"y": 283.55,
				"type": "barracks",
				"level": 0,
				"population": 5,
				"color": 6710886,
				"marker_id": 561
			},
			{
				"depth": 163,
				"x": 306.5,
				"y": 472.5,
				"type": "fort",
				"level": 2,
				"population": 2,
				"color": 6710886,
				"marker_id": 561
			},
			{
				"depth": 167,
				"x": 482.45,
				"y": 127.55,
				"type": "barracks",
				"level": 0,
				"population": 5,
				"color": 6710886,
				"marker_id": 561
			}
		]
	},
	"l7": {
		"id": "l7",
		"layout_id": 1391,
		"layout_frame": 8,
		"layout_label": "l7",
		"scene_key": "seventh_level",
		"background_id": 880,
		"bonus_disabled": false,
		"tutorial_script": "",
		"tutorial": {},
		"ai_markers": [
			{
				"color": 11796480,
				"strategy": "easy",
				"marker_id": 798,
				"depth": 231
			}
		],
		"buildings": [
			{
				"depth": 195,
				"x": 696.9,
				"y": 499.55,
				"type": "barracks",
				"level": 2,
				"population": 30,
				"color": 11796480,
				"marker_id": 561
			},
			{
				"depth": 199,
				"x": 94.3,
				"y": 84.9,
				"type": "barracks",
				"level": 2,
				"population": 30,
				"color": 29153,
				"marker_id": 561
			},
			{
				"depth": 203,
				"x": 189.65,
				"y": 511.6,
				"type": "barracks",
				"level": 1,
				"population": 15,
				"color": 6710886,
				"marker_id": 561
			},
			{
				"depth": 207,
				"x": 553.3,
				"y": 508.6,
				"type": "barracks",
				"level": 0,
				"population": 10,
				"color": 6710886,
				"marker_id": 561
			},
			{
				"depth": 211,
				"x": 667.75,
				"y": 98.05,
				"type": "barracks",
				"level": 1,
				"population": 15,
				"color": 6710886,
				"marker_id": 561
			},
			{
				"depth": 215,
				"x": 408.25,
				"y": 296.4,
				"type": "fort",
				"level": 4,
				"population": 10,
				"color": 6710886,
				"marker_id": 561
			},
			{
				"depth": 219,
				"x": 253.1,
				"y": 80.4,
				"type": "barracks",
				"level": 0,
				"population": 10,
				"color": 6710886,
				"marker_id": 561
			},
			{
				"depth": 223,
				"x": 129.35,
				"y": 230.05,
				"type": "barracks",
				"level": 0,
				"population": 10,
				"color": 6710886,
				"marker_id": 561
			},
			{
				"depth": 227,
				"x": 670.3,
				"y": 359.65,
				"type": "barracks",
				"level": 0,
				"population": 10,
				"color": 6710886,
				"marker_id": 561
			}
		]
	},
	"l8": {
		"id": "l8",
		"layout_id": 1391,
		"layout_frame": 9,
		"layout_label": "l8",
		"scene_key": "eighth_level",
		"background_id": 885,
		"bonus_disabled": true,
		"tutorial_script": "res://src/modules/tutorial/eighth_level_tutorial.gd",
		"tutorial": {
			"root_id": 955,
			"actions_id": 954,
			"text_id": 920,
			"actor_id": 586,
			"actions_frames": 11,
			"text_frames": 1,
			"good_frame": 6,
			"action_labels": {
				"start1": 1,
				"click1": 2,
				"charging1": 3,
				"attack1": 4,
				"freeze1": 5,
				"good": 6,
				"start2": 7,
				"click2": 8,
				"charging2": 9,
				"attack2": 10,
				"freeze2": 11
			},
			"x": -44.8,
			"y": 336.15
		},
		"ai_markers": [],
		"buildings": [
			{
				"depth": 128,
				"x": 568.35,
				"y": 111.15,
				"type": "fort",
				"level": 2,
				"population": 30,
				"color": 11796480,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 132,
				"x": 241.85,
				"y": 203.15,
				"type": "lab",
				"level": 0,
				"population": 50,
				"color": 29153,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 136,
				"x": 568.35,
				"y": 295.15,
				"type": "fort",
				"level": 2,
				"population": 30,
				"color": 11796480,
				"marker_id": 561,
				"scale_value": 1.0
			}
		],
		"walls": [],
		"waypoints": []
	},
	"l9": {
		"id": "l9",
		"layout_id": 1391,
		"layout_frame": 10,
		"layout_label": "l9",
		"scene_key": "ninth_level",
		"background_id": 961,
		"bonus_disabled": true,
		"tutorial_script": "res://src/modules/tutorial/ninth_level_tutorial.gd",
		"tutorial": {
			"root_id": 1030,
			"actions_id": 1029,
			"text_id": 0,
			"actor_id": 0,
			"actions_frames": 16,
			"text_frames": 0,
			"action_labels": {
				"info_infect": 1,
				"upgrade_infect": 2,
				"add_jellies": 3,
				"create_infect": 4,
				"charging_infect": 5,
				"select_infect": 6,
				"shoot_infect": 7,
				"after_infect": 8,
				"info_capture": 9,
				"upgrade_capture": 10,
				"create_capture": 11,
				"charging_capture": 12,
				"select_capture": 13,
				"shoot_capture": 14,
				"after_capture": 15,
				"final": 16
			},
			"x": 0.0,
			"y": 0.0
		},
		"ai_markers": [
			{
				"color": 11796480,
				"strategy": "easy",
				"marker_id": 798,
				"depth": 201
			}
		],
		"buildings": [
			{
				"depth": 173,
				"x": 727.05,
				"y": 277.65,
				"type": "barracks",
				"level": 1,
				"population": 1,
				"color": 11796480,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 177,
				"x": 63.4,
				"y": 277.65,
				"type": "barracks",
				"level": 4,
				"population": 30,
				"color": 29153,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 181,
				"x": 727.05,
				"y": 137.95,
				"type": "barracks",
				"level": 0,
				"population": 5,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 185,
				"x": 63.4,
				"y": 137.95,
				"type": "barracks",
				"level": 0,
				"population": 10,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 189,
				"x": 352.45,
				"y": 277.7,
				"type": "fort",
				"level": 4,
				"population": 50,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 193,
				"x": 595.5,
				"y": 277.7,
				"type": "lab",
				"level": 0,
				"population": 5,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 197,
				"x": 482.45,
				"y": 377.45,
				"type": "fort",
				"level": 3,
				"population": 30,
				"color": 11796480,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 203,
				"x": 200.2,
				"y": 277.65,
				"type": "lab",
				"level": 0,
				"population": 10,
				"color": 29153,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 207,
				"x": 63.4,
				"y": 415.5,
				"type": "barracks",
				"level": 0,
				"population": 10,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 211,
				"x": 480.45,
				"y": 177.95,
				"type": "fort",
				"level": 3,
				"population": 30,
				"color": 11796480,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 215,
				"x": 727.05,
				"y": 415.5,
				"type": "barracks",
				"level": 0,
				"population": 5,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 1.0
			}
		],
		"walls": [],
		"waypoints": []
	},
	"l10": {
		"id": "l10",
		"layout_id": 1391,
		"layout_frame": 11,
		"layout_label": "l10",
		"scene_key": "tenth_level",
		"background_id": 1035,
		"bonus_disabled": true,
		"tutorial_script": "res://src/modules/tutorial/tenth_level_tutorial.gd",
		"tutorial": {
			"root_id": 1087,
			"actions_id": 1063,
			"text_id": 1086,
			"actor_id": 586,
			"actions_frames": 7,
			"text_frames": 1,
			"good_frame": 6,
			"action_labels": {
				"start": 1,
				"barracks": 2,
				"fort": 3,
				"lab": 4,
				"fill": 5,
				"good": 6,
				"final": 7
			},
			"x": -44.8,
			"y": 336.15
		},
		"ai_markers": [],
		"buildings": [
			{
				"depth": 197,
				"x": 606.7,
				"y": 192.25,
				"type": "fort",
				"level": 3,
				"population": 30,
				"color": 11796480,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 201,
				"x": 289.2,
				"y": 124.25,
				"type": "house",
				"level": 0,
				"population": 10,
				"color": 29153,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 205,
				"x": 289.2,
				"y": 261.25,
				"type": "house",
				"level": 0,
				"population": 10,
				"color": 29153,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 209,
				"x": 175.2,
				"y": 192.75,
				"type": "house",
				"level": 0,
				"population": 10,
				"color": 29153,
				"marker_id": 561,
				"scale_value": 1.0
			}
		],
		"walls": [],
		"waypoints": []
	},
	"l11": {
		"id": "l11",
		"layout_id": 1391,
		"layout_frame": 12,
		"layout_label": "l11",
		"scene_key": "eleventh_level",
		"background_id": 1091,
		"bonus_disabled": false,
		"tutorial_script": "",
		"tutorial": {},
		"ai_markers": [
			{
				"color": 11796480,
				"strategy": "easy",
				"marker_id": 798,
				"depth": 194
			}
		],
		"buildings": [
			{
				"depth": 154,
				"x": 86.5,
				"y": 280.2,
				"type": "barracks",
				"level": 2,
				"population": 10,
				"color": 29153,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 158,
				"x": 719.4,
				"y": 280.2,
				"type": "barracks",
				"level": 2,
				"population": 10,
				"color": 11796480,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 162,
				"x": 197.65,
				"y": 387.25,
				"type": "house",
				"level": 0,
				"population": 5,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 166,
				"x": 197.65,
				"y": 187.25,
				"type": "house",
				"level": 0,
				"population": 5,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 170,
				"x": 604.1,
				"y": 187.25,
				"type": "house",
				"level": 0,
				"population": 5,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 174,
				"x": 604.1,
				"y": 387.25,
				"type": "house",
				"level": 0,
				"population": 5,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 178,
				"x": 313.8,
				"y": 280.2,
				"type": "house",
				"level": 0,
				"population": 5,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 182,
				"x": 492.1,
				"y": 280.2,
				"type": "house",
				"level": 0,
				"population": 5,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 186,
				"x": 405.75,
				"y": 468.15,
				"type": "house",
				"level": 0,
				"population": 5,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 190,
				"x": 405.75,
				"y": 111.2,
				"type": "house",
				"level": 0,
				"population": 5,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 1.0
			}
		],
		"walls": [],
		"waypoints": []
	},
	"l12": {
		"id": "l12",
		"layout_id": 1391,
		"layout_frame": 13,
		"layout_label": "l12",
		"scene_key": "twelfth_level",
		"background_id": 1105,
		"bonus_disabled": false,
		"tutorial_script": "",
		"tutorial": {},
		"ai_markers": [
			{
				"color": 11796480,
				"strategy": "expand",
				"marker_id": 1106,
				"depth": 215
			}
		],
		"buildings": [
			{
				"depth": 187,
				"x": 85.25,
				"y": 80.7,
				"type": "barracks",
				"level": 1,
				"population": 10,
				"color": 29153,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			},
			{
				"depth": 191,
				"x": 589.4,
				"y": 517.8,
				"type": "barracks",
				"level": 0,
				"population": 10,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			},
			{
				"depth": 195,
				"x": 195.2,
				"y": 71.7,
				"type": "barracks",
				"level": 0,
				"population": 10,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			},
			{
				"depth": 199,
				"x": 694.9,
				"y": 509.7,
				"type": "barracks",
				"level": 1,
				"population": 10,
				"color": 11796480,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			},
			{
				"depth": 203,
				"x": 300.5,
				"y": 86.7,
				"type": "barracks",
				"level": 0,
				"population": 10,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			},
			{
				"depth": 207,
				"x": 493.45,
				"y": 461.75,
				"type": "barracks",
				"level": 0,
				"population": 10,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			},
			{
				"depth": 211,
				"x": 417.15,
				"y": 270.4,
				"type": "fort",
				"level": 3,
				"population": 5,
				"color": 29153,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			},
			{
				"depth": 217,
				"x": 440.4,
				"y": 370.7,
				"type": "barracks",
				"level": 0,
				"population": 10,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			},
			{
				"depth": 221,
				"x": 380.95,
				"y": 161.75,
				"type": "barracks",
				"level": 0,
				"population": 10,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			}
		],
		"walls": [],
		"waypoints": []
	},
	"l13": {
		"id": "l13",
		"layout_id": 1391,
		"layout_frame": 14,
		"layout_label": "l13",
		"scene_key": "thirteenth_level",
		"background_id": 1125,
		"bonus_disabled": false,
		"tutorial_script": "",
		"tutorial": {},
		"ai_markers": [
			{
				"color": 11796480,
				"strategy": "defense",
				"marker_id": 1126,
				"depth": 401
			}
		],
		"buildings": [
			{
				"depth": 353,
				"x": 101.25,
				"y": 498.1,
				"type": "barracks",
				"level": 2,
				"population": 15,
				"color": 29153,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			},
			{
				"depth": 357,
				"x": 110.45,
				"y": 372.25,
				"type": "house",
				"level": 0,
				"population": 10,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			},
			{
				"depth": 361,
				"x": 159.2,
				"y": 167.15,
				"type": "house",
				"level": 0,
				"population": 10,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			},
			{
				"depth": 365,
				"x": 689.9,
				"y": 84.2,
				"type": "barracks",
				"level": 4,
				"population": 30,
				"color": 11796480,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			},
			{
				"depth": 369,
				"x": 310.5,
				"y": 73.15,
				"type": "house",
				"level": 0,
				"population": 10,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			},
			{
				"depth": 373,
				"x": 690.45,
				"y": 236.25,
				"type": "house",
				"level": 0,
				"population": 10,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			},
			{
				"depth": 377,
				"x": 540.4,
				"y": 76.2,
				"type": "house",
				"level": 0,
				"population": 10,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			},
			{
				"depth": 381,
				"x": 258.4,
				"y": 532.25,
				"type": "house",
				"level": 0,
				"population": 10,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			},
			{
				"depth": 385,
				"x": 277.2,
				"y": 378.8,
				"type": "fort",
				"level": 3,
				"population": 40,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			},
			{
				"depth": 389,
				"x": 521.15,
				"y": 215.85,
				"type": "fort",
				"level": 3,
				"population": 40,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			},
			{
				"depth": 393,
				"x": 639.45,
				"y": 401.2,
				"type": "house",
				"level": 0,
				"population": 10,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			},
			{
				"depth": 397,
				"x": 508.45,
				"y": 510.2,
				"type": "house",
				"level": 0,
				"population": 10,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			}
		],
		"walls": [],
		"waypoints": []
	},
	"l14": {
		"id": "l14",
		"layout_id": 1391,
		"layout_frame": 15,
		"layout_label": "l14",
		"scene_key": "fourteenth_level",
		"background_id": 1133,
		"bonus_disabled": false,
		"tutorial_script": "",
		"tutorial": {},
		"ai_markers": [
			{
				"color": 35840,
				"strategy": "lab",
				"marker_id": 1134,
				"depth": 359
			}
		],
		"buildings": [
			{
				"depth": 191,
				"x": 678.6,
				"y": 98.2,
				"type": "lab",
				"level": 0,
				"population": 10,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			},
			{
				"depth": 195,
				"x": 623.35,
				"y": 302.8,
				"type": "fort",
				"level": 4,
				"population": 40,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			},
			{
				"depth": 199,
				"x": 213.95,
				"y": 387.15,
				"type": "barracks",
				"level": 0,
				"population": 10,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			},
			{
				"depth": 203,
				"x": 353.2,
				"y": 527.95,
				"type": "barracks",
				"level": 0,
				"population": 10,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			},
			{
				"depth": 207,
				"x": 213.95,
				"y": 231.6,
				"type": "barracks",
				"level": 0,
				"population": 10,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			},
			{
				"depth": 335,
				"x": 74.7,
				"y": 515.95,
				"type": "barracks",
				"level": 2,
				"population": 10,
				"color": 29153,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			},
			{
				"depth": 339,
				"x": 492.55,
				"y": 387.15,
				"type": "barracks",
				"level": 0,
				"population": 10,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			},
			{
				"depth": 343,
				"x": 74.7,
				"y": 98.2,
				"type": "barracks",
				"level": 0,
				"population": 10,
				"color": 35840,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			},
			{
				"depth": 347,
				"x": 678.6,
				"y": 515.95,
				"type": "lab",
				"level": 0,
				"population": 10,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			},
			{
				"depth": 351,
				"x": 353.2,
				"y": 79.2,
				"type": "barracks",
				"level": 0,
				"population": 10,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			},
			{
				"depth": 355,
				"x": 492.55,
				"y": 231.6,
				"type": "barracks",
				"level": 0,
				"population": 10,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 0.899993896484375
			}
		],
		"walls": [
			{
				"depth": 361,
				"marker_id": 1136,
				"x": -5.9,
				"y": 302.0,
				"width": 598.6,
				"height": 3.45,
				"rotation_degrees": 0.0
			},
			{
				"depth": 363,
				"marker_id": 1136,
				"x": 716.1,
				"y": 302.0,
				"width": 97.7,
				"height": 3.45,
				"rotation_degrees": 0.0
			},
			{
				"depth": 369,
				"marker_id": 1136,
				"x": 592.35,
				"y": 301.9,
				"width": 16.95,
				"height": 46.15,
				"rotation_degrees": 73.19750175788334
			},
			{
				"depth": 371,
				"marker_id": 1136,
				"x": 589.25,
				"y": 302.4,
				"width": 23.2,
				"height": 49.7,
				"rotation_degrees": -67.55169359187799
			}
		],
		"waypoints": [
			{
				"depth": 365,
				"x": 678.2,
				"y": 241.6,
				"marker_id": 1138
			},
			{
				"depth": 367,
				"x": 678.2,
				"y": 367.35,
				"marker_id": 1138
			}
		]
	},
	"l15": {
		"id": "l15",
		"layout_id": 1391,
		"layout_frame": 16,
		"layout_label": "l15",
		"scene_key": "fifteenth_level",
		"background_id": 1150,
		"bonus_disabled": false,
		"tutorial_script": "",
		"tutorial": {},
		"ai_markers": [
			{
				"color": 0,
				"strategy": "smart",
				"marker_id": 1151,
				"depth": 371
			}
		],
		"buildings": [
			{
				"depth": 335,
				"x": 711.9,
				"y": 83.3,
				"type": "barracks",
				"level": 2,
				"population": 10,
				"color": 0,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 339,
				"x": 89.3,
				"y": 512.15,
				"type": "barracks",
				"level": 4,
				"population": 25,
				"color": 29153,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 343,
				"x": 113.65,
				"y": 376.1,
				"type": "barracks",
				"level": 0,
				"population": 5,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 347,
				"x": 323.25,
				"y": 264.4,
				"type": "fort",
				"level": 4,
				"population": 15,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 351,
				"x": 248.2,
				"y": 525.75,
				"type": "barracks",
				"level": 0,
				"population": 5,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 355,
				"x": 688.8,
				"y": 249.35,
				"type": "barracks",
				"level": 1,
				"population": 5,
				"color": 0,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 359,
				"x": 492.75,
				"y": 243.4,
				"type": "barracks",
				"level": 0,
				"population": 5,
				"color": 0,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 363,
				"x": 523.8,
				"y": 80.4,
				"type": "barracks",
				"level": 1,
				"population": 5,
				"color": 0,
				"marker_id": 561,
				"scale_value": 1.0
			},
			{
				"depth": 367,
				"x": 467.25,
				"y": 407.45,
				"type": "fort",
				"level": 4,
				"population": 15,
				"color": 6710886,
				"marker_id": 561,
				"scale_value": 1.0
			}
		],
		"walls": [],
		"waypoints": []
	},

}

const STAGE_SEVEN_PATH: String = "res://src/shared/level_definitions_stage07.gd"
static var _stage_seven_levels: Dictionary = {}

static func _additional_levels() -> Dictionary:
	if _stage_seven_levels.is_empty() and ResourceLoader.exists(STAGE_SEVEN_PATH):
		var definitions: Script = load(STAGE_SEVEN_PATH)
		if definitions != null:
			_stage_seven_levels = definitions.get_script_constant_map().get("LEVELS", {})
	return _stage_seven_levels

static func is_implemented(level_id: StringName) -> bool:
	return LEVELS.has(String(level_id)) or _additional_levels().has(String(level_id))

static func get_definition(level_id: StringName) -> JGResult:
	if not is_implemented(level_id):
		return JGResult.fail(&"level_not_implemented", &"RangeError", level_id)
	if LEVELS.has(String(level_id)):
		return JGResult.ok(LEVELS[String(level_id)])
	return JGResult.ok(_additional_levels()[String(level_id)])
