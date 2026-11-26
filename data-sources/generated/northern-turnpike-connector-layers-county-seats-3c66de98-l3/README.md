# Northern Turnpike Connector Layers — County Seats

WorldWideView Rust data-source package for `arcgis.3c66de9844fc.l3`.

ArcGIS FeatureServer layer 'County Seats' from 'Northern Turnpike Connector Layers'. The mission of the Northern Turnpike Connector Task Force is to evaluate the Northern Turnpike Connector corridor, which extends from the northern terminus of the Florida Turnpike northwest to the Suncoast Parkway.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3c66de9844fc480092695b41a2c8ce19
- Service: https://services1.arcgis.com/O1JpcwDW8sjYuddV/arcgis/rest/services/Northern_Turnpike_Connecter/FeatureServer
- Layer: `County Seats` (`esriGeometryPoint`)
- Owner: `William.Isaacs@dot.state.fl.us_fdot`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
