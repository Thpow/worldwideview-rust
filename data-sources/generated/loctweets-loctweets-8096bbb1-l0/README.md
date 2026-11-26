# loctweets

WorldWideView Rust data-source package for `arcgis.8096bbb197d0.l0`.

ArcGIS FeatureServer layer 'loctweets' from 'loctweets'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8096bbb197d04fdd8ad33fc4b2b6f970
- Service: https://services5.arcgis.com/0OTVzJS4K09zlixn/arcgis/rest/services/loctweets/FeatureServer
- Layer: `loctweets` (`esriGeometryPoint`)
- Owner: `SurveyPublisher-NDMC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
