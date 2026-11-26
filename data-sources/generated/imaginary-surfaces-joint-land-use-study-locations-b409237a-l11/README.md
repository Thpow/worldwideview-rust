# Imaginary Surfaces — Joint Land Use Study Locations

WorldWideView Rust data-source package for `arcgis.b409237aca20.l11`.

ArcGIS FeatureServer layer 'Joint Land Use Study Locations' from 'Imaginary Surfaces'. Imaginary surfaces surrounding military installations or heliports. This layer is also used in the military & compatibility portion of the Maryland SmartDG tool.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b409237aca204a6d9a6e6047dc0823b7
- Service: https://services.arcgis.com/njFNhDsUCentVYJW/arcgis/rest/services/Imaginary_Surfaces/FeatureServer
- Layer: `Joint Land Use Study Locations` (`esriGeometryPoint`)
- Owner: `mdplanning`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
