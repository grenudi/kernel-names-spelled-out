// SPDX-License-Identifier: GPL-2.0-only
/*
 * Driver for the Samsung S6E3FA5 command-mode AMOLED panel (Google Pixel 2, OnePlus 5).
 *
 * Structure adapted to the v7.3 panel API from Jami Kettunen's out-of-tree
 * driver for the OnePlus 5 (GPL-2.0-only). The init sequence, reset sequence,
 * off delays and timings are the Pixel 2's own, read as facts (register values,
 * delays, porches) from the phone's own overlay partition (dtbo entry 3, the
 * S6E3FA5 node) and written here in our own words.
 */

#include <linux/backlight.h>
#include <linux/delay.h>
#include <linux/gpio/consumer.h>
#include <linux/module.h>
#include <linux/of.h>
#include <linux/regulator/consumer.h>

#include <video/mipi_display.h>

#include <drm/drm_mipi_dsi.h>
#include <drm/drm_modes.h>
#include <drm/drm_panel.h>

struct r_ssp_ds__record__samsung_s6e3fa5_panel__driver_state {
	struct drm_panel o_drmp__object__direct_rendering_manager_panel;
	struct mipi_dsi_device *o_dsid__object__display_serial_interface_device;
	struct regulator_bulk_data a_ps__array__power_supplies[2];
	struct gpio_desc *o_rgpio__object__reset_general_purpose_input_output;
};

static inline struct r_ssp_ds__record__samsung_s6e3fa5_panel__driver_state *c_ssp_dsfp__conversion__samsung_s6e3fa5_panel__driver_state_from_panel(struct drm_panel *o_drmp__object__direct_rendering_manager_panel)
{
	return container_of(o_drmp__object__direct_rendering_manager_panel, struct r_ssp_ds__record__samsung_s6e3fa5_panel__driver_state, o_drmp__object__direct_rendering_manager_panel);
}

/*
 * Reset: the stock tree's sequence is high 1 ms, low 1 ms, high 10 ms on the
 * physical pin; the line is active low, so asserted = low.
 */
static void s_ssp_rrs__step__samsung_s6e3fa5_panel__run_reset_sequence(struct r_ssp_ds__record__samsung_s6e3fa5_panel__driver_state *o_ds__object__driver_state)
{
	gpiod_set_value_cansleep(o_ds__object__driver_state->o_rgpio__object__reset_general_purpose_input_output, 0);
	usleep_range(1000, 2000);
	gpiod_set_value_cansleep(o_ds__object__driver_state->o_rgpio__object__reset_general_purpose_input_output, 1);
	usleep_range(1000, 2000);
	gpiod_set_value_cansleep(o_ds__object__driver_state->o_rgpio__object__reset_general_purpose_input_output, 0);
	usleep_range(10000, 11000);
}

/*
 * The stock tree's on-commands, in order: sleep out, 120 ms, tearing effect on,
 * 0x53 = 0x20, one vendor register (0xbb) between the 0xf0 unlock and lock,
 * display on.
 */
static int s_ssp_stoc__step__samsung_s6e3fa5_panel__send_turn_on_commands(struct r_ssp_ds__record__samsung_s6e3fa5_panel__driver_state *o_ds__object__driver_state)
{
	struct mipi_dsi_multi_context c_dsics__context__display_serial_interface_command_sequence = { .dsi = o_ds__object__driver_state->o_dsid__object__display_serial_interface_device };

	o_ds__object__driver_state->o_dsid__object__display_serial_interface_device->mode_flags |= MIPI_DSI_MODE_LPM;

	mipi_dsi_dcs_exit_sleep_mode_multi(&c_dsics__context__display_serial_interface_command_sequence);
	mipi_dsi_msleep(&c_dsics__context__display_serial_interface_command_sequence, 120);
	mipi_dsi_dcs_set_tear_on_multi(&c_dsics__context__display_serial_interface_command_sequence, MIPI_DSI_DCS_TEAR_MODE_VBLANK);
	mipi_dsi_dcs_write_seq_multi(&c_dsics__context__display_serial_interface_command_sequence, MIPI_DCS_WRITE_CONTROL_DISPLAY, 0x20);
	mipi_dsi_dcs_write_seq_multi(&c_dsics__context__display_serial_interface_command_sequence, 0xf0, 0x5a, 0x5a);
	mipi_dsi_dcs_write_seq_multi(&c_dsics__context__display_serial_interface_command_sequence, 0xbb, 0x54, 0x00, 0x36, 0x20, 0xf3);
	mipi_dsi_dcs_write_seq_multi(&c_dsics__context__display_serial_interface_command_sequence, 0xf0, 0xa5, 0xa5);
	mipi_dsi_dcs_set_display_on_multi(&c_dsics__context__display_serial_interface_command_sequence);

	return c_dsics__context__display_serial_interface_command_sequence.accum_err;
}

static int c_ssp_poai__callback__samsung_s6e3fa5_panel__power_on_and_initialize(struct drm_panel *o_drmp__object__direct_rendering_manager_panel)
{
	struct r_ssp_ds__record__samsung_s6e3fa5_panel__driver_state *o_ds__object__driver_state = c_ssp_dsfp__conversion__samsung_s6e3fa5_panel__driver_state_from_panel(o_drmp__object__direct_rendering_manager_panel);
	struct device *o_d__object__device = &o_ds__object__driver_state->o_dsid__object__display_serial_interface_device->dev;
	int ec_r__error_code__result;

	ec_r__error_code__result = regulator_bulk_enable(ARRAY_SIZE(o_ds__object__driver_state->a_ps__array__power_supplies), o_ds__object__driver_state->a_ps__array__power_supplies);
	if (ec_r__error_code__result < 0) {
		dev_err(o_d__object__device, "Failed to enable regulators: %d\n", ec_r__error_code__result);
		return ec_r__error_code__result;
	}

	s_ssp_rrs__step__samsung_s6e3fa5_panel__run_reset_sequence(o_ds__object__driver_state);

	ec_r__error_code__result = s_ssp_stoc__step__samsung_s6e3fa5_panel__send_turn_on_commands(o_ds__object__driver_state);
	if (ec_r__error_code__result < 0) {
		dev_err(o_d__object__device, "Failed to initialize panel: %d\n", ec_r__error_code__result);
		gpiod_set_value_cansleep(o_ds__object__driver_state->o_rgpio__object__reset_general_purpose_input_output, 1);
		regulator_bulk_disable(ARRAY_SIZE(o_ds__object__driver_state->a_ps__array__power_supplies), o_ds__object__driver_state->a_ps__array__power_supplies);
		return ec_r__error_code__result;
	}

	return 0;
}

static int c_ssp_toapd__callback__samsung_s6e3fa5_panel__turn_off_and_power_down(struct drm_panel *o_drmp__object__direct_rendering_manager_panel)
{
	struct r_ssp_ds__record__samsung_s6e3fa5_panel__driver_state *o_ds__object__driver_state = c_ssp_dsfp__conversion__samsung_s6e3fa5_panel__driver_state_from_panel(o_drmp__object__direct_rendering_manager_panel);
	struct mipi_dsi_multi_context c_dsics__context__display_serial_interface_command_sequence = { .dsi = o_ds__object__driver_state->o_dsid__object__display_serial_interface_device };

	o_ds__object__driver_state->o_dsid__object__display_serial_interface_device->mode_flags &= ~MIPI_DSI_MODE_LPM;

	mipi_dsi_dcs_set_display_off_multi(&c_dsics__context__display_serial_interface_command_sequence);
	mipi_dsi_msleep(&c_dsics__context__display_serial_interface_command_sequence, 10);
	mipi_dsi_dcs_enter_sleep_mode_multi(&c_dsics__context__display_serial_interface_command_sequence);
	mipi_dsi_msleep(&c_dsics__context__display_serial_interface_command_sequence, 150);

	gpiod_set_value_cansleep(o_ds__object__driver_state->o_rgpio__object__reset_general_purpose_input_output, 1);
	regulator_bulk_disable(ARRAY_SIZE(o_ds__object__driver_state->a_ps__array__power_supplies), o_ds__object__driver_state->a_ps__array__power_supplies);

	return 0;
}

/*
 * Command mode: the host chooses the timing; the stock tree gives 60 Hz,
 * porches 18/82/10 and 8/16/2, 62x110 mm.
 */
static const struct drm_display_mode c_ssp_dm__constant__samsung_s6e3fa5_panel__display_mode = {
	.clock = (1080 + 18 + 10 + 82) * (1920 + 8 + 2 + 16) * 60 / 1000,
	.hdisplay = 1080,
	.hsync_start = 1080 + 18,
	.hsync_end = 1080 + 18 + 10,
	.htotal = 1080 + 18 + 10 + 82,
	.vdisplay = 1920,
	.vsync_start = 1920 + 8,
	.vsync_end = 1920 + 8 + 2,
	.vtotal = 1920 + 8 + 2 + 16,
	.width_mm = 62,
	.height_mm = 110,
};

static int c_ssp_rdm__callback__samsung_s6e3fa5_panel__report_display_modes(struct drm_panel *o_drmp__object__direct_rendering_manager_panel,
			     struct drm_connector *o_c__object__connector)
{
	struct drm_display_mode *o_dm__object__display_mode;

	o_dm__object__display_mode = drm_mode_duplicate(o_c__object__connector->dev, &c_ssp_dm__constant__samsung_s6e3fa5_panel__display_mode);
	if (!o_dm__object__display_mode)
		return -ENOMEM;

	drm_mode_set_name(o_dm__object__display_mode);
	o_dm__object__display_mode->type = DRM_MODE_TYPE_DRIVER | DRM_MODE_TYPE_PREFERRED;
	o_c__object__connector->display_info.width_mm = o_dm__object__display_mode->width_mm;
	o_c__object__connector->display_info.height_mm = o_dm__object__display_mode->height_mm;
	drm_mode_probed_add(o_c__object__connector, o_dm__object__display_mode);

	return 1;
}

static const struct drm_panel_funcs t_ssp_pf__table__samsung_s6e3fa5_panel__panel_functions = {
	.prepare = c_ssp_poai__callback__samsung_s6e3fa5_panel__power_on_and_initialize,
	.unprepare = c_ssp_toapd__callback__samsung_s6e3fa5_panel__turn_off_and_power_down,
	.get_modes = c_ssp_rdm__callback__samsung_s6e3fa5_panel__report_display_modes,
};

/*
 * The stock tree sets the level with an 8-bit DCS write (0x51, 1..255): one
 * byte, not the two of the 16-bit helper.
 */
static int c_ssp_sbl__callback__samsung_s6e3fa5_panel__set_backlight_level(struct backlight_device *o_bd__object__backlight_device)
{
	struct mipi_dsi_device *o_dsid__object__display_serial_interface_device = bl_get_data(o_bd__object__backlight_device);
	u8 l_b__level__brightness = backlight_get_brightness(o_bd__object__backlight_device);
	int ec_r__error_code__result;

	ec_r__error_code__result = mipi_dsi_dcs_write(o_dsid__object__display_serial_interface_device, MIPI_DCS_SET_DISPLAY_BRIGHTNESS,
				 &l_b__level__brightness, sizeof(l_b__level__brightness));

	return ec_r__error_code__result < 0 ? ec_r__error_code__result : 0;
}

static const struct backlight_ops t_ssp_bo__table__samsung_s6e3fa5_panel__backlight_operations = {
	.update_status = c_ssp_sbl__callback__samsung_s6e3fa5_panel__set_backlight_level,
};

static int c_ssp_btd__callback__samsung_s6e3fa5_panel__bind_to_device(struct mipi_dsi_device *o_dsid__object__display_serial_interface_device)
{
	struct device *o_d__object__device = &o_dsid__object__display_serial_interface_device->dev;
	const struct backlight_properties c_bp__constant__backlight_properties = {
		.type = BACKLIGHT_RAW,
		.brightness = 255,
		.max_brightness = 255,
	};
	struct r_ssp_ds__record__samsung_s6e3fa5_panel__driver_state *o_ds__object__driver_state;
	int ec_r__error_code__result;

	o_ds__object__driver_state = devm_drm_panel_alloc(o_d__object__device, struct r_ssp_ds__record__samsung_s6e3fa5_panel__driver_state, o_drmp__object__direct_rendering_manager_panel,
				   &t_ssp_pf__table__samsung_s6e3fa5_panel__panel_functions, DRM_MODE_CONNECTOR_DSI);
	if (IS_ERR(o_ds__object__driver_state))
		return PTR_ERR(o_ds__object__driver_state);

	o_ds__object__driver_state->a_ps__array__power_supplies[0].supply = "vddio";
	o_ds__object__driver_state->a_ps__array__power_supplies[1].supply = "vci";
	ec_r__error_code__result = devm_regulator_bulk_get(o_d__object__device, ARRAY_SIZE(o_ds__object__driver_state->a_ps__array__power_supplies), o_ds__object__driver_state->a_ps__array__power_supplies);
	if (ec_r__error_code__result < 0)
		return dev_err_probe(o_d__object__device, ec_r__error_code__result, "Failed to get regulators\n");

	o_ds__object__driver_state->o_rgpio__object__reset_general_purpose_input_output = devm_gpiod_get(o_d__object__device, "reset", GPIOD_OUT_HIGH);
	if (IS_ERR(o_ds__object__driver_state->o_rgpio__object__reset_general_purpose_input_output))
		return dev_err_probe(o_d__object__device, PTR_ERR(o_ds__object__driver_state->o_rgpio__object__reset_general_purpose_input_output),
				     "Failed to get reset-gpios\n");

	o_ds__object__driver_state->o_dsid__object__display_serial_interface_device = o_dsid__object__display_serial_interface_device;
	mipi_dsi_set_drvdata(o_dsid__object__display_serial_interface_device, o_ds__object__driver_state);

	o_dsid__object__display_serial_interface_device->lanes = 4;
	o_dsid__object__display_serial_interface_device->format = MIPI_DSI_FMT_RGB888;
	/* command mode: no MIPI_DSI_MODE_VIDEO flag, the host reads the tearing-effect line */
	o_dsid__object__display_serial_interface_device->mode_flags = MIPI_DSI_CLOCK_NON_CONTINUOUS;

	o_ds__object__driver_state->o_drmp__object__direct_rendering_manager_panel.prepare_prev_first = true;

	o_ds__object__driver_state->o_drmp__object__direct_rendering_manager_panel.backlight =
		devm_backlight_device_register(o_d__object__device, dev_name(o_d__object__device), o_d__object__device, o_dsid__object__display_serial_interface_device,
					       &t_ssp_bo__table__samsung_s6e3fa5_panel__backlight_operations, &c_bp__constant__backlight_properties);
	if (IS_ERR(o_ds__object__driver_state->o_drmp__object__direct_rendering_manager_panel.backlight))
		return dev_err_probe(o_d__object__device, PTR_ERR(o_ds__object__driver_state->o_drmp__object__direct_rendering_manager_panel.backlight),
				     "Failed to create backlight\n");

	drm_panel_add(&o_ds__object__driver_state->o_drmp__object__direct_rendering_manager_panel);

	ec_r__error_code__result = mipi_dsi_attach(o_dsid__object__display_serial_interface_device);
	if (ec_r__error_code__result < 0) {
		dev_err(o_d__object__device, "Failed to attach to DSI host: %d\n", ec_r__error_code__result);
		drm_panel_remove(&o_ds__object__driver_state->o_drmp__object__direct_rendering_manager_panel);
		return ec_r__error_code__result;
	}

	return 0;
}

static void c_ssp_ufd__callback__samsung_s6e3fa5_panel__unbind_from_device(struct mipi_dsi_device *o_dsid__object__display_serial_interface_device)
{
	struct r_ssp_ds__record__samsung_s6e3fa5_panel__driver_state *o_ds__object__driver_state = mipi_dsi_get_drvdata(o_dsid__object__display_serial_interface_device);
	int ec_r__error_code__result;

	ec_r__error_code__result = mipi_dsi_detach(o_dsid__object__display_serial_interface_device);
	if (ec_r__error_code__result < 0)
		dev_err(&o_dsid__object__display_serial_interface_device->dev, "Failed to detach from DSI host: %d\n", ec_r__error_code__result);

	drm_panel_remove(&o_ds__object__driver_state->o_drmp__object__direct_rendering_manager_panel);
}

static const struct of_device_id t_ssp_ofm__table__samsung_s6e3fa5_panel__open_firmware_matches[] = {
	{ .compatible = "samsung,s6e3fa5" },
	{ /* sentinel */ }
};
MODULE_DEVICE_TABLE(of, t_ssp_ofm__table__samsung_s6e3fa5_panel__open_firmware_matches);

static struct mipi_dsi_driver r_ssp_dsid__registration__samsung_s6e3fa5_panel__display_serial_interface_driver = {
	.probe = c_ssp_btd__callback__samsung_s6e3fa5_panel__bind_to_device,
	.remove = c_ssp_ufd__callback__samsung_s6e3fa5_panel__unbind_from_device,
	.driver = {
		.name = "panel-samsung-s6e3fa5",
		.of_match_table = t_ssp_ofm__table__samsung_s6e3fa5_panel__open_firmware_matches,
	},
};
module_mipi_dsi_driver(r_ssp_dsid__registration__samsung_s6e3fa5_panel__display_serial_interface_driver);

MODULE_AUTHOR("Jami Kettunen <jami.kettunen@protonmail.com>");
MODULE_DESCRIPTION("DRM driver for the Samsung S6E3FA5 command mode AMOLED DSI panel");
MODULE_LICENSE("GPL");
