# Land Ownership

WorldWideView Rust data-source package for `arcgis.8add18efa182.l39`.

ArcGIS FeatureServer layer 'Land Ownership' from 'Land Ownership'. The PAD-US geodatabase was originally developed to organize and assess the management status (i.e. apply 'GAP Status Code') of elements of biodiversity protection by identifying species and plant communities not adequately represented in existing conservation lands ( https://www.usgs.gov/core-science-systems/science-analytics-and-synthesis/gap ). I

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8add18efa18246b4a785ea566ee6bca5
- Service: https://services.arcgis.com/9ecg2KpMLcsUv1Oh/arcgis/rest/services/Land_Ownership/FeatureServer
- Layer: `Land Ownership` (`esriGeometryPolygon`)
- Owner: `Geothermal0`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
