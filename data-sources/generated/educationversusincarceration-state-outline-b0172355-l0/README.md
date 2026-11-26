# Education Versus Incarceration — State Outline

WorldWideView Rust data-source package for `arcgis.b01723554cf8.l0`.

ArcGIS FeatureServer layer 'State Outline' from 'EducationVersusIncarceration'. This layer displays the per inmate and per student spending in 2014.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b01723554cf8461dbe622be46b1f73c0
- Service: https://services1.arcgis.com/4yjifSiIG17X0gW4/arcgis/rest/services/EducationVersusIncarceration/FeatureServer
- Layer: `State Outline` (`esriGeometryPolygon`)
- Owner: `JenniferBell_UO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
