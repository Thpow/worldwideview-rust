# Refinery Corridor Industrial Site Emissions

WorldWideView Rust data-source package for `arcgis.d18dd7018e75.l0`.

ArcGIS FeatureServer layer 'IndustrialSite_Emissions' from 'Refinery Corridor Industrial Site Emissions'. TRI and CAP air emissions data is mapped for the East Bay's North Coast Refinery Corridor

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d18dd7018e754f95afed61585beab32e
- Service: https://services.arcgis.com/jDGuO8tYggdCCnUJ/arcgis/rest/services/RefineryCorridor_IndustrialSiteEmissions/FeatureServer
- Layer: `IndustrialSite_Emissions` (`esriGeometryPoint`)
- Owner: `Ferrar@FracTracker.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
