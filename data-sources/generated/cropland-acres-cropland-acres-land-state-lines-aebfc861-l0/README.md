# % Cropland (Acres Cropland/Acres Land) — state lines

WorldWideView Rust data-source package for `arcgis.aebfc861477e.l0`.

ArcGIS FeatureServer layer 'state_lines' from '% Cropland (Acres Cropland/Acres Land)'. Percent of available county land used for cropland farming in Minnesota, Iowa, Illinois, and Wisconsin.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aebfc861477e4e0c8eeab49bfd384483
- Service: https://services.arcgis.com/8df8p0NlLFEShl0r/arcgis/rest/services/TRY_AGAIN_Export_to_AGOL_gdb/FeatureServer
- Layer: `state_lines` (`esriGeometryPolygon`)
- Owner: `nicho855_UMN`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
