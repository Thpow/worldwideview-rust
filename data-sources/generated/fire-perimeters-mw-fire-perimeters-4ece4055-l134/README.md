# Fire Perimeters MW — Fire Perimeters

WorldWideView Rust data-source package for `arcgis.4ece40551fd6.l134`.

ArcGIS FeatureServer layer 'Fire_Perimeters' from 'Fire_Perimeters_MW'. Provides a reasonable view of the spatial distribution of past large fires. Due to missing perimeters (see Use Limitations) this layer should be used carefully for statistical analysis and reporting. Please contact the CAL FIRE Fire and Resource Assessment Program for a detailed exaplaination of the limitations of the data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4ece40551fd645bd80e9ce619fd1f6db
- Service: https://services1.arcgis.com/qDIoVrQGSaQYXp0A/arcgis/rest/services/Fire_Perimeters_MW/FeatureServer
- Layer: `Fire_Perimeters` (`esriGeometryPolygon`)
- Owner: `Lauren.Connor`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
