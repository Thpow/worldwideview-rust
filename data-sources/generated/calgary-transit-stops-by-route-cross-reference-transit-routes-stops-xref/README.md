# Calgary Transit Stops by Route Cross Reference — Transit Routes STOPS XREF PT V

WorldWideView Rust data-source package for `arcgis.57db3798fd34.l0`.

ArcGIS FeatureServer layer 'TRANSIT_ROUTES_STOPS_XREF_PT_V' from 'Calgary Transit Stops by Route Cross Reference'. A point layer of all stops for each Calgary Transit route. A stop used by multiple routes will exist multiple times.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=57db3798fd344e25a7a760dab8386c16
- Service: https://services1.arcgis.com/AVP60cs0Q9PEA8rH/arcgis/rest/services/Calgary_Transit_Stops_by_Route_Cross_Reference/FeatureServer
- Layer: `TRANSIT_ROUTES_STOPS_XREF_PT_V` (`esriGeometryPoint`)
- Owner: `calgary.ca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
