# OC Astronomy Locations

WorldWideView Rust data-source package for `arcgis.8e96aa122b92.l0`.

ArcGIS FeatureServer layer 'Locations' from 'OC Astronomy Locations'. Astronomy Clubs, Observatories, Planetariums. Locations for Oakland County GIS April and August 2016, Map of the Month.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8e96aa122b924bb498dbd84f55cb2a5e
- Service: https://services1.arcgis.com/GE4Idg9FL97XBa3P/arcgis/rest/services/AstroServiceLocations/FeatureServer
- Layer: `Locations` (`esriGeometryPoint`)
- Owner: `OCAGOAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
