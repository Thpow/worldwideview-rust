# UMRS Terminals

WorldWideView Rust data-source package for `arcgis.90c85ddd3c9e.l0`.

ArcGIS FeatureServer layer 'UMRS Terminals' from 'UMRS Terminals'. Layer contains terminal (dock) data for the UMRS, Illinois, and Missouri Rivers. Data was obtained from the USACE Navigation Data Center. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=90c85ddd3c9e46e0bf850ff78dfb254a
- Service: https://services3.arcgis.com/wPPMe5A6TnW0nbD4/arcgis/rest/services/UMRS_Terminals/FeatureServer
- Layer: `UMRS Terminals` (`esriGeometryPoint`)
- Owner: `UMRBA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
