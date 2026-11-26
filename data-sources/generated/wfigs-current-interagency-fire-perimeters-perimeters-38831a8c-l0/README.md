# WFIGS Current Interagency Fire Perimeters

WorldWideView Rust data-source package for `arcgis.38831a8c53e6.l0`.

ArcGIS FeatureServer layer 'Perimeters' from 'WFIGS Current Interagency Fire Perimeters'. Best available perimeters for recent and ongoing wildland fires in the United States. This map layer is managed by the Wildland Fire Interagency Geospatial Services (WFIGS).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=38831a8c53e643bab2cbe334c5b9d9c1
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/WFIGS_Interagency_Perimeters_Current/FeatureServer
- Layer: `Perimeters` (`esriGeometryPolygon`)
- Owner: `PaulNewmanClk`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
