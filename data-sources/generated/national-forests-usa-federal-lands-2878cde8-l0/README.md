# National Forests — USA Federal Lands

WorldWideView Rust data-source package for `arcgis.2878cde822d8.l0`.

ArcGIS FeatureServer layer 'USA Federal Lands' from 'National Forests'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2878cde822d8425c88199956cc2762e2
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_Forest_Service_Lands/FeatureServer
- Layer: `USA Federal Lands` (`esriGeometryPolygon`)
- Owner: `layermanager`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
