# Refugee Tents

WorldWideView Rust data-source package for `arcgis.e63d2b35c484.l0`.

ArcGIS FeatureServer layer 'Refugee_Tents' from 'Refugee_Tents'. Refugee Tent polygon data used for the service area and closest facility analysis. Attribute data has been trimmed down to become more readable.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e63d2b35c4844728b5485a5b4b20c799
- Service: https://services.arcgis.com/LG9Yn2oFqZi5PnO5/arcgis/rest/services/Refugee_Tents/FeatureServer
- Layer: `Refugee_Tents` (`esriGeometryPolygon`)
- Owner: `vdesrosier_esriaiddev`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
