# Coronavirus Cases current — Current Cases

WorldWideView Rust data-source package for `arcgis.979a7cb417de.l0`.

ArcGIS FeatureServer layer 'Current Cases' from 'CoronavirusCases_current'. A feature layer view used in the in the Coronavirus Case Dashboard and Community Impact Dashboard to view current case information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=979a7cb417de4cfea34082354729cc86
- Service: https://services3.arcgis.com/RVAJnWJd9M0xRdYG/arcgis/rest/services/CoronavirusCases_current/FeatureServer
- Layer: `Current Cases` (`esriGeometryPolygon`)
- Owner: `EvanstonGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
