# Homicides in Allegheny County

WorldWideView Rust data-source package for `arcgis.a149f734dbbe.l1`.

ArcGIS FeatureServer layer 'Homicide Heat Map 2016-2021' from 'Homicides in Allegheny County_WFL1'. Homicides in Allegheny County from 2007-2021. Data from Allegheny County Office of the Medical Examiner. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a149f734dbbe44cb987f1f3b9fd031f8
- Service: https://services1.arcgis.com/vdNDkVykv9vEWFX4/arcgis/rest/services/Homicides_in_Allegheny_County_WFL1/FeatureServer
- Layer: `Homicide Heat Map 2016-2021` (`esriGeometryPoint`)
- Owner: `Nicholas.Cotter@AlleghenyCounty.US`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
