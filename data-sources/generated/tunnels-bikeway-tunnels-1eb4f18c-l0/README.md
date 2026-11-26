# Bikeway Tunnels

WorldWideView Rust data-source package for `arcgis.1eb4f18c9bdf.l0`.

ArcGIS FeatureServer layer 'Bikeway Tunnels' from 'Tunnels'. Bikeway tunnel assets for the City of Dublin, Ohio, including location, inspection, condition, and maintenance information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1eb4f18c9bdf40d5acfdc8454e9c9433
- Service: https://services1.arcgis.com/NqY8dnPSEdMJhuRw/arcgis/rest/services/Buildings/FeatureServer
- Layer: `Bikeway Tunnels` (`esriGeometryPoint`)
- Owner: `rjtaylor@dublin.oh.us_DublinOhio`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
