# African boxthorn

WorldWideView Rust data-source package for `arcgis.aee179cc51eb.l1`.

ArcGIS FeatureServer layer 'African boxthorn' from 'Layer: Weed layers for weed map app'. Weed layers for use in the Queensland weed map app. Re-instating this as a service (18th July 2022). The layers should be sourced from farming biosecurity service on 'Spatial-gis' but am unable to change legend using that service. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aee179cc51eb46b39ec0997e98bb7dbc
- Service: https://services1.arcgis.com/HrMiNYsSqqPpLTDE/arcgis/rest/services/WeedServiceForWeedApp/FeatureServer
- Layer: `African boxthorn` (`esriGeometryPolygon`)
- Owner: `bqspatial_qgsp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
