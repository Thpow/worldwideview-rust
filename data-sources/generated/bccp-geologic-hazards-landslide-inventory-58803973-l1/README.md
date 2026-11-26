# BCCP Geologic Hazards — Landslide Inventory

WorldWideView Rust data-source package for `arcgis.588039731dce.l1`.

ArcGIS FeatureServer layer 'Landslide Inventory' from 'BCCP Geologic Hazards'. Boulder County Comprehensive Plan Map Geologic Hazards

- ArcGIS item: https://www.arcgis.com/home/item.html?id=588039731dce4b90adc8301c8755ba35
- Service: https://services3.arcgis.com/0jWpHMuhmHsukKE3/arcgis/rest/services/BCCP_Geologic_Hazards/FeatureServer
- Layer: `Landslide Inventory` (`esriGeometryPolygon`)
- Owner: `dhaines_bouldercounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
