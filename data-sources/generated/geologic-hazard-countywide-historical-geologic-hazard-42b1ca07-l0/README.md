# Geologic Hazard Countywide - Historical — Geologic Hazard

WorldWideView Rust data-source package for `arcgis.42b1ca073e6c.l0`.

ArcGIS FeatureServer layer 'Geologic Hazard' from 'Geologic Hazard Countywide - Historical'. Geologic Hazard/Alquist Priolo zones within Sonoma County. The feature class support post-2017 Sonoma County Complex Fire web applications. NOTICE: Dataset has been replaced by Sonoma County Alquist-Priolo Fault Zones effective February 22, 2024. (AGOL Item: https://sonomacounty.maps.arcgis.com/home/item.html?id=5987f3b75584449baeba965508565151).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=42b1ca073e6c49d2aa74d0247a467eb9
- Service: https://services1.arcgis.com/P5Mv5GY5S66M8Z1Q/arcgis/rest/services/Geologic_Hazard_Countywide/FeatureServer
- Layer: `Geologic Hazard` (`esriGeometryPolygon`)
- Owner: `sc_prmdgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
