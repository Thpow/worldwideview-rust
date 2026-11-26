# SM3 Cities

WorldWideView Rust data-source package for `arcgis.f73c856b746c.l0`.

ArcGIS FeatureServer layer 'SM3_Cities' from 'SM3_Cities'. The main cities reported in the interviews conducted by the Observatory with Nigerians along the route to Libya, Mali, Niger and Tunisia. Cities are classified and designated as Departure, Transit or Interview. The size represents the frequency.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f73c856b746c4ffda80bdccee49ed142
- Service: https://services.arcgis.com/CbP1OSrPsO5TBdCd/arcgis/rest/services/SM3_Cities/FeatureServer
- Layer: `SM3_Cities` (`esriGeometryPoint`)
- Owner: `L0renz0771`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
