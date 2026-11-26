# Runoff Data in the Santa Ana River Watershed — Wastewater Treatment Plant Discharge Locations

WorldWideView Rust data-source package for `arcgis.cfdcdc2eca19.l21`.

ArcGIS FeatureServer layer 'Wastewater Treatment Plant Discharge Locations' from 'Runoff Data in the Santa Ana River Watershed'. Map showing Santa Ana River, two stream gauges, wastewater treatment facilities, and lakes and reservoirs to correlate to figures of runoff data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cfdcdc2eca194b3a9dd5d3df648ff4ca
- Service: https://services9.arcgis.com/S87ZWifpvPdYZ4nJ/arcgis/rest/services/Runoff_Publisher_SOB/FeatureServer
- Layer: `Wastewater Treatment Plant Discharge Locations` (`esriGeometryPoint`)
- Owner: `ChinoBasinEditor`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
