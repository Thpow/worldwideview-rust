# Airports in Minnesota — Airport

WorldWideView Rust data-source package for `arcgis.223c1fe1cdb7.l0`.

ArcGIS FeatureServer layer 'AIRPORT' from 'Airports in Minnesota'. Pilots use this data to gather information about the places they intend to land. Others may use this data to be aware of airspace concerns for operating drones or constructing towers or power lines.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=223c1fe1cdb74668910c0568660bf7a8
- Service: https://webgis.dot.state.mn.us/65agsf1/rest/services/sdw_trans/AIRPORT/FeatureServer
- Layer: `AIRPORT` (`esriGeometryPoint`)
- Owner: `MnDOT_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
