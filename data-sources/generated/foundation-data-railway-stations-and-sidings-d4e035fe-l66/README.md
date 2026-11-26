# Foundation data — Railway stations and sidings

WorldWideView Rust data-source package for `arcgis.d4e035fe07fe.l66`.

ArcGIS FeatureServer layer 'Railway stations and sidings' from 'Foundation data'. Feature Service showing whole of state data sets maintained by the Department of Natural Resources Mines and Energy, Queensland.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d4e035fe07fe43198b6b35a1145ead31
- Service: https://spatial-gis.information.qld.gov.au/arcgis/rest/services/Basemaps/FoundationData/FeatureServer
- Layer: `Railway stations and sidings` (`esriGeometryPoint`)
- Owner: `RilipoAGOL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
