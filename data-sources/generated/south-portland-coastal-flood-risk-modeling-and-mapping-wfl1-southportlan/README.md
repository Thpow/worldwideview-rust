# South Portland Coastal Flood Risk Modeling and Mapping — South Portland AOI

WorldWideView Rust data-source package for `arcgis.1e7806030461.l0`.

ArcGIS FeatureServer layer 'SouthPortland_AOI' from 'South_Portland_Coastal_Flood_Risk_Modeling_and_Mapping_WFL1'. The Maine Silver Jackets team developed a set of coastal flood risk data layers to support local resilience planning. The USACE New England District modeled three different storm intensities (10-yr, 25-yr, and 100-yr) based on historic analogues (Patriot's Day Storm of April 15-17, 2007; Bomb Cyclone of Jan 4-6, 2018; and the Blizzard of Feb 4-10, 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1e78060304614e32903ab5405233bc96
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/South_Portland_Coastal_Flood_Risk_Modeling_and_Mapping_WFL1/FeatureServer
- Layer: `SouthPortland_AOI` (`esriGeometryPolygon`)
- Owner: `rmorse_GMRI`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
