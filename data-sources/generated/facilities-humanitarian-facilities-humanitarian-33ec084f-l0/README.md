# Facilities Humanitarian

WorldWideView Rust data-source package for `arcgis.33ec084ff499.l0`.

ArcGIS FeatureServer layer 'Facilities_Humanitarian' from 'Facilities_Humanitarian'. View Point Layer for locating any type of humanitarian resource location, i.e. food, water, medical, law enforcement, etc. Put together for Hurricane Helene Response efforts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=33ec084ff4994cc2b5f33411e16dfa0f
- Service: https://services.arcgis.com/NuWFvHYDMVmmxMeM/arcgis/rest/services/Facilities_Humanitarian_view/FeatureServer
- Layer: `Facilities_Humanitarian` (`esriGeometryPoint`)
- Owner: `ResponseRecovery.NCDOT.GOV`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
