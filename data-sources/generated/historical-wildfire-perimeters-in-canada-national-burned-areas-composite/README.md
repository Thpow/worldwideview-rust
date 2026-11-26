# Historical Wildfire Perimeters in Canada — National Burned Areas Composite

WorldWideView Rust data-source package for `arcgis.82264f7d8a75.l0`.

ArcGIS FeatureServer layer 'National_Burned_Areas_Composite' from 'Historical Wildfire Perimeters in Canada'. The NBAC is a national, geospatial burned area product compiled annually since 1972 for annual estimates of carbon emissions. A rule-based decision process is used to select the best burned area perimeters from a number of available data providers. // La CNSB est un outil de cartographie nationale et géospatiale des superficies brûlées compilé chaq

- ArcGIS item: https://www.arcgis.com/home/item.html?id=82264f7d8a7548ce820b571a184e997e
- Service: https://services.arcgis.com/wjcPoefzjpzCgffS/arcgis/rest/services/Historical_Wildfire_Perimeters_in_Canada/FeatureServer
- Layer: `National_Burned_Areas_Composite` (`esriGeometryPolygon`)
- Owner: `EsriCanadaContent`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
