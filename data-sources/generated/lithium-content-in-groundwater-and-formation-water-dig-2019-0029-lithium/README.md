# Lithium Content Formation Water WebM

WorldWideView Rust data-source package for `arcgis.fd251450944c.l0`.

ArcGIS FeatureServer layer 'Lithium_Content_Formation_Water__WebM' from 'Lithium Content in Groundwater and Formation Water (DIG 2019-0029)'. To provide data on lithium concentrations in groundwater and formation water analyses in Alberta. Data were compiled from AGS published datasets and industry mineral assessment reports to support the Minerals of Alberta MAP 590 and help the user identify both areas of potential and areas with gaps of information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fd251450944c4bb6b8867c8269ab4408
- Service: https://services2.arcgis.com/jQV6VMr2Loovu7GU/arcgis/rest/services/Lithium_Content_in_Formation_Water/FeatureServer
- Layer: `Lithium_Content_Formation_Water__WebM` (`esriGeometryPoint`)
- Owner: `alberta-geological-survey`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
