# COS Background — Creek

WorldWideView Rust data-source package for `arcgis.b2aa3e41c3bc.l0`.

ArcGIS FeatureServer layer 'Creek' from 'COS_Background_gdb'. This gdb contains background files to help fill in visual data for use in the Colorado Springs Bike to Work Day map.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b2aa3e41c3bc4c9d8fced54b54062d33
- Service: https://services1.arcgis.com/V0JDguEsaeBdf94U/arcgis/rest/services/COS_Background_gdb/FeatureServer
- Layer: `Creek` (`esriGeometryPolyline`)
- Owner: `Theresa.Randall@coloradosprings.gov_coloradosprings`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
