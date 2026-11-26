# Missoula County Wildfire Hazard Assessment Web Layer 2018 — missoulacounty catchement

WorldWideView Rust data-source package for `arcgis.215d6e4018ab.l0`.

ArcGIS FeatureServer layer 'missoulacounty_catchement_hazardinfo_countyclip022118' from 'Missoula County Wildfire Hazard Assessment Web Layer 2018'. This layer shows mapped risk assessments that delineate wildfire hazard across the landscape. The risk assessments use scientifically-driven fire simulation models based on inputs like vegetation, topography, historical weather, wildfire ignition patterns, and community values. Local experts like firefighters, foresters, land use planners, and fire

- ArcGIS item: https://www.arcgis.com/home/item.html?id=215d6e4018ab4dd2a2bfce8f4d966270
- Service: https://services1.arcgis.com/NQWYt9dWr9BlL9QE/arcgis/rest/services/MissoulaWildfireHazardRiskLayer/FeatureServer
- Layer: `missoulacounty_catchement_hazardinfo_countyclip022118` (`esriGeometryPolygon`)
- Owner: `jhulla@missoulacounty.us_MCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
