# Maui Wildfire Risk Dashboard Map — Fire Stations

WorldWideView Rust data-source package for `arcgis.d76158220fd6.l0`.

ArcGIS FeatureServer layer 'Fire Stations' from 'Maui Wildfire Risk Dashboard Map_WFL1'. Map showing wildfire risk areas, census tracts, fire stations, and Lahaina burn scar imagery on Maui.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d76158220fd645b3a8f1f397e7c29e9b
- Service: https://services1.arcgis.com/Ezk9fcjSUkeadg6u/arcgis/rest/services/Maui_Wildfire_Risk_Dashboard_Map_WFL1/FeatureServer
- Layer: `Fire Stations` (`esriGeometryPoint`)
- Owner: `campbell10_uagis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
