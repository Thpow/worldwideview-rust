# Airports — Aviation Facilities

WorldWideView Rust data-source package for `arcgis.7f9ea04de874.l0`.

ArcGIS FeatureServer layer 'Aviation Facilities' from 'Airports'. This National Geospatial Data Asset (NGDA) dataset, shared as a Bureau of Transportation Statistics feature layer, displays aviation facilities in the United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7f9ea04de87442eeb06be62b66ffda50
- Service: https://services.arcgis.com/xOi1kZaI0eWDREZv/ArcGIS/rest/services/NTAD_Aviation_Facilities/FeatureServer
- Layer: `Aviation Facilities` (`esriGeometryPoint`)
- Owner: `dharker_MACOG`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
