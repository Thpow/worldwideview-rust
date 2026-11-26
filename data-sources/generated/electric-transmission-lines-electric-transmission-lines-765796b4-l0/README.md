# Electric Transmission Lines

WorldWideView Rust data-source package for `arcgis.765796b44c0d.l0`.

ArcGIS FeatureServer layer 'Electric_Transmission_Lines' from 'Electric Transmission Lines'. Electric transmission lines as imported from DLG and traced from orthoimagery and lidar surface models. Some distribution lines could be included

- ArcGIS item: https://www.arcgis.com/home/item.html?id=765796b44c0d4bff8356a5e752cb68cf
- Service: https://services8.arcgis.com/8PAo5HGmvRMlF2eU/arcgis/rest/services/Electric_Transmission_Lines/FeatureServer
- Layer: `Electric_Transmission_Lines` (`esriGeometryPolyline`)
- Owner: `OR_FRAMEWORK`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
