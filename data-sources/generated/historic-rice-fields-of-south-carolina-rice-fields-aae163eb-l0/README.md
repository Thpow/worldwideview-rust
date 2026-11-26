# Historic Rice Fields of South Carolina — Rice fields

WorldWideView Rust data-source package for `arcgis.aae163eb419c.l0`.

ArcGIS FeatureServer layer 'Rice fields' from 'Historic Rice Fields of South Carolina'. Using ArcGIS Online (AGOL) we developed an application to use as a workspace for headsup digitizing of rice fields. The application allowed us to identify rice fields using a combination of remotely sensed data sources that included satellite imagery (ArcGIS Online World Imagery MapServer), aerial photographs, National Wetlands Inventory (Wilen and

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aae163eb419c4b0a8147202c50ad67c0
- Service: https://services1.arcgis.com/x5wCko8UnSi4h0CB/arcgis/rest/services/Rice_fields/FeatureServer
- Layer: `Rice fields` (`esriGeometryPolygon`)
- Owner: `rcoen@clemson.edu_Clemson`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
