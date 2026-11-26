# McCall construction site

WorldWideView Rust data-source package for `arcgis.daca9cb06aeb.l0`.

ArcGIS FeatureServer layer 'McCall construction site' from 'ConstructionSite'. Fictitious construction site in McCall, Idaho.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=daca9cb06aeb48fea20457c6c71a7d58
- Service: https://services.arcgis.com/ue9rwulIoeLEI9bj/arcgis/rest/services/ConstructionSite/FeatureServer
- Layer: `McCall construction site` (`esriGeometryPolygon`)
- Owner: `EsriTrainingSvc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
