# IRA

WorldWideView Rust data-source package for `arcgis.258859cf84e5.l1`.

ArcGIS FeatureServer layer 'Power Plants (closed after 12/31/2009)' from 'IRA_WFL1'. Map composed to show mines that closed after Dec. 31, 1999

- ArcGIS item: https://www.arcgis.com/home/item.html?id=258859cf84e54a2f98213c920c957ea0
- Service: https://services9.arcgis.com/9NSsJKjbseNHCAQD/arcgis/rest/services/IRA_WFL1/FeatureServer
- Layer: `Power Plants (closed after 12/31/2009)` (`esriGeometryPoint`)
- Owner: `amyers76_PRI`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
