# VDOT Railroad Crossings: GIS_DATA.SDE_VDOT_RAIL_GIS

WorldWideView Rust data-source package for `arcgis.93dfe47bd2a3.l0`.

ArcGIS FeatureServer layer 'GIS_DATA.SDE_VDOT_RAIL_GIS' from 'VDOT Railroad Crossings'. This linear referenced data layer provides point geometry that is used for inventory and analysis of all public at-grade railroad tracks that cross Virginia Department of Transportation maintained roadways.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=93dfe47bd2a34a319a01864b3f3878a7
- Service: https://services.arcgis.com/p5v98VHDX9Atv3l7/arcgis/rest/services/VDOT_RAIL_GIS/FeatureServer
- Layer: `GIS_DATA.SDE_VDOT_RAIL_GIS` (`esriGeometryPoint`)
- Owner: `vdot`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
