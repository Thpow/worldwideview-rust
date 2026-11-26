# Asthma Risk Index — Air Now Current Site Da USA

WorldWideView Rust data-source package for `arcgis.71875f516986.l4`.

ArcGIS FeatureServer layer 'Air_Now_Current_Site_Da_USA' from 'Asthma Risk Index_WFL1'. Composite index of thermal hotspots, particulate matter, and asthma crude prevalence to calculate a risk factor by county in the US. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=71875f5169864527b7f5ffa7ecc62309
- Service: https://services1.arcgis.com/YiULsZbgRKmBtdZN/arcgis/rest/services/Asthma_Risk_Index_WFL1/FeatureServer
- Layer: `Air_Now_Current_Site_Da_USA` (`esriGeometryPoint`)
- Owner: `aacolwel@uvm.edu_UVM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
