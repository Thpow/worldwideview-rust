# Elevation Points

WorldWideView Rust data-source package for `arcgis.84e9f8571ed2.l0`.

ArcGIS FeatureServer layer 'Elevation Points' from 'Elevation Points'. Basic Description: The point feature class Elevation Points represents in 842 locations in Pompeii of surveyed elevation points in meters above sea level.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=84e9f8571ed24cd2868f3a00340b3aca
- Service: https://services.arcgis.com/2gdL2gxYNFY2TOUb/arcgis/rest/services/PBMP_NavMap2_ELP/FeatureServer
- Layer: `Elevation Points` (`esriGeometryPoint`)
- Owner: `epoehler_UMass_Amherst`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
