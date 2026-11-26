# Wards (chicago gis)

WorldWideView Rust data-source package for `arcgis.2911bff3294f.l1`.

ArcGIS FeatureServer layer 'Wards' from 'Wards'. Chicago Wards

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2911bff3294f492f9660e33a48b6fcd3
- Service: https://services7.arcgis.com/A03QrhyHnDaUmK0W/arcgis/rest/services/Wards/FeatureServer
- Layer: `Wards` (`esriGeometryPolygon`)
- Owner: `chicago_gis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
