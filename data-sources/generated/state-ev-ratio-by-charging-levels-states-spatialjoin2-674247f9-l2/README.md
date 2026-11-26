# State EV Ratio By Charging Levels — States Spatial Join2

WorldWideView Rust data-source package for `arcgis.674247f9ccde.l2`.

ArcGIS FeatureServer layer 'States_SpatialJoin2' from 'State_EV_Ratio_By_Charging_Levels'. This layer contains NREL EV charging stations summed up to the state by level 1, 2, and 3 charging stations. Registered vehicles counts from USDOT are summed up at the state level.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=674247f9ccde4c57a3a2f5406bd3889c
- Service: https://services1.arcgis.com/4yjifSiIG17X0gW4/arcgis/rest/services/State_EV_Ratio_By_Charging_Levels/FeatureServer
- Layer: `States_SpatialJoin2` (`esriGeometryPoint`)
- Owner: `stevenaviles_UO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
