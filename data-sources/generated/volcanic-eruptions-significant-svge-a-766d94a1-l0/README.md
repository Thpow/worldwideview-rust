# Volcanic Eruptions (Significant) — SVGE A (sappleton Education)

WorldWideView Rust data-source package for `arcgis.766d94a1dc24.l0`.

ArcGIS FeatureServer layer 'SVGE_A' from 'Volcanic Eruptions (Significant) '. Significant volcanic eruptions, as defined by NOAA, are those that cause fatalities, cause damage totaling approximately one million USD, have a volcanic explosivity index of six or more, or cause a tsunami or major earthquake.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=766d94a1dc244b3d970ccba208fcd7d9
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/test_Significant_Global_Volcanic_Eruptions_1/FeatureServer
- Layer: `SVGE_A` (`esriGeometryPoint`)
- Owner: `sappleton_Education`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
