# CalTrans Hospital Heliports (CA Office of Emergency Services GIS)

WorldWideView Rust data-source package for `arcgis.5861cf9d0a03.l0`.

ArcGIS FeatureServer layer 'Hospital Heliports' from 'CalTrans Hospital Heliports'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5861cf9d0a03460e8e99edd17b1ddd84
- Service: https://gisdata.dot.ca.gov/arcgis/rest/services/CHaviation/Hospital_Heliports/FeatureServer
- Layer: `Hospital Heliports` (`esriGeometryPoint`)
- Owner: `CA_Office_of_Emergency_Services_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
