# Pedestrian Network — PARIS Pathway Source C V

WorldWideView Rust data-source package for `arcgis.4214dc986573.l0`.

ArcGIS FeatureServer layer 'PARIS_PATHWAY_SOURCE_C_V' from 'Pedestrian Network'. Provides detailed information about the surfaces that form the overall pedestrian network within The City of Calgary.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4214dc9865734973a713924292d22767
- Service: https://services1.arcgis.com/AVP60cs0Q9PEA8rH/arcgis/rest/services/Pedestrian_Network/FeatureServer
- Layer: `PARIS_PATHWAY_SOURCE_C_V` (`esriGeometryPolyline`)
- Owner: `calgary.ca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
