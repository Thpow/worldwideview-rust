# EJScreen — EJScreen SPC Region

WorldWideView Rust data-source package for `arcgis.529b9dd6d5f4.l0`.

ArcGIS FeatureServer layer 'EJScreen_SPC_Region' from 'EJScreen'. EJScreen Data showing the SPC Regions CTs in relation to the National and States 90th percentile for Particulate Matter 2.5, Ozone, Diesel Particulate Matter, Air Toxics Cancer Risk, Air Toxics Respiratory Hazard Index, Toxic Releases to Air, Traffic Proximity, Lead Paint, RMP Facility Proximity, Hazardous Waste Proximity, Superfund Proximity, Unde

- ArcGIS item: https://www.arcgis.com/home/item.html?id=529b9dd6d5f44aba9fbc4dc3a43f9c43
- Service: https://services3.arcgis.com/MV5wh5WkCMqlwISp/arcgis/rest/services/EJScreen/FeatureServer
- Layer: `EJScreen_SPC_Region` (`esriGeometryPolygon`)
- Owner: `spcgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
