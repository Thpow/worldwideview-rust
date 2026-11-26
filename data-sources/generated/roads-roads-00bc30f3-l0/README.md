# Roads: Roads

WorldWideView Rust data-source package for `arcgis.00bc30f320e5.l0`.

ArcGIS FeatureServer layer 'Roads' from 'Roads'. Consolidated layer of road arcs with classifications and more. Based on Pierce County Roads layer with additional local data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=00bc30f320e54b0ca4eb6b015621fbc0
- Service: https://services.arcgis.com/Vf718JZV3goJ8GJT/arcgis/rest/services/Roads/FeatureServer
- Layer: `Roads` (`esriGeometryPolyline`)
- Owner: `Edgewood1`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
