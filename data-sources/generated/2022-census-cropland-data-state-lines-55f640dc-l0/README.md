# 2022 Census Cropland Data — state lines

WorldWideView Rust data-source package for `arcgis.55f640dcea1b.l0`.

ArcGIS FeatureServer layer 'state_lines' from '2022 Census Cropland Data'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=55f640dcea1b4e178461b3ebf1b6fed3
- Service: https://services.arcgis.com/8df8p0NlLFEShl0r/arcgis/rest/services/2022_Census_Cropland_Data/FeatureServer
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
