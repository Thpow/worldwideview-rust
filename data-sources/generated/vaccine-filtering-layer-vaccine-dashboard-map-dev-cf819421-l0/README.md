# Vaccine Filtering Layer — Vaccine Dashboard Map DEV

WorldWideView Rust data-source package for `arcgis.cf8194217464.l0`.

ArcGIS FeatureServer layer 'Vaccine Dashboard Map DEV' from 'Vaccine Filtering Layer'. Vaccine Base Map minus islands that extended past the international date line, used for filtering

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cf81942174644efca9f7ac62a93c2787
- Service: https://services1.arcgis.com/WzFsmainVTuD5KML/arcgis/rest/services/Vaccine_Base_Map_Minus_Select_Islands/FeatureServer
- Layer: `Vaccine Dashboard Map DEV` (`esriGeometryPolygon`)
- Owner: `dhss.covid.admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
