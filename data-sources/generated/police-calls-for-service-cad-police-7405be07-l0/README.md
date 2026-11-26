# Police Calls for Service — CAD Police

WorldWideView Rust data-source package for `arcgis.7405be0742a8.l0`.

ArcGIS FeatureServer layer 'CAD_Police' from 'Police Calls for Service'. Police calls for service, including 911 calls, posted by City of Cleveland Public Safety, Division of Police.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7405be0742a846ab94c4988ddfe6e581
- Service: https://services3.arcgis.com/dty2kHktVXHrqO8i/arcgis/rest/services/CAD_Police/FeatureServer
- Layer: `CAD_Police` (`esriGeometryPoint`)
- Owner: `opendataCLE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
