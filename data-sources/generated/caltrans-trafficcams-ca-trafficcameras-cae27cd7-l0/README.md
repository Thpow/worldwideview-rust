# CalTrans TrafficCams — CA Traffic Cameras

WorldWideView Rust data-source package for `arcgis.cae27cd73185.l0`.

ArcGIS FeatureServer layer 'CA_TrafficCameras' from 'CalTrans_TrafficCams'. CalTrans traffic camera locations with links to live images

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cae27cd73185413cad9ca8a6e4e3e51f
- Service: https://services3.arcgis.com/BRw9oAFsMtCIHtra/arcgis/rest/services/CalTrans_TrafficCams/FeatureServer
- Layer: `CA_TrafficCameras` (`esriGeometryPoint`)
- Owner: `dutyofficer_laemd`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
