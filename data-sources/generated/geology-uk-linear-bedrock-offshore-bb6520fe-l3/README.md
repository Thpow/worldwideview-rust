# Geology UK — Linear Bedrock Offshore

WorldWideView Rust data-source package for `arcgis.bb6520fe535a.l3`.

ArcGIS FeatureServer layer 'Linear Bedrock Offshore' from 'Geology _UK_'. This layer displays the geology of the United Kingdom, including the onshore and offshore bedrock, linear structures, dyke intrusions and hydrogeology.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bb6520fe535a4faabc9b2832e9b8841b
- Service: https://services8.arcgis.com/7L75T5PDROpCazRR/arcgis/rest/services/Geology__UK_/FeatureServer
- Layer: `Linear Bedrock Offshore` (`esriGeometryPolyline`)
- Owner: `geosihsd`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
