# mile marker (NRGeo2016)

WorldWideView Rust data-source package for `arcgis.3715539fbc9c.l3`.

ArcGIS FeatureServer layer 'mile marker' from 'MVPDATA_20171127_view'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3715539fbc9c479e8059780ce769949f
- Service: https://services5.arcgis.com/qntyUycFQYFTkQS6/arcgis/rest/services/MVPDATA_20171127_view/FeatureServer
- Layer: `mile marker` (`esriGeometryPoint`)
- Owner: `NRGeo2016`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
