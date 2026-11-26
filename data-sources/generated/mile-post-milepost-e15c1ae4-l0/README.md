# Mile Post: MilePost

WorldWideView Rust data-source package for `arcgis.e15c1ae4e1e6.l0`.

ArcGIS FeatureServer layer 'MilePost' from 'Mile Post'. Mileposts are included as part of CSCL to assist in emergency dispatchg to locations along an arterial highway or other location in the City.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e15c1ae4e1e64f828f7f1ab4225ef55a
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/MilePost_view/FeatureServer
- Layer: `MilePost` (`esriGeometryPoint`)
- Owner: `maps.nyc.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
