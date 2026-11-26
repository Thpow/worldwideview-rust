# Roads and Trails

WorldWideView Rust data-source package for `arcgis.019c22c12390.l0`.

ArcGIS FeatureServer layer 'Roads and Trails' from 'Roads and Trails'. Roads and trails for Inn Above Tide maps

- ArcGIS item: https://www.arcgis.com/home/item.html?id=019c22c1239045afa52c56c5316a1239
- Service: https://services2.arcgis.com/Pw6oQMuXLspbq6zz/arcgis/rest/services/roads_and_trails/FeatureServer
- Layer: `Roads and Trails` (`esriGeometryPolyline`)
- Owner: `mtukman`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
