# COVID Graph Data — COVID OW

WorldWideView Rust data-source package for `arcgis.50407df1b562.l0`.

ArcGIS FeatureServer layer 'COVID_OW' from 'COVID_Graph_Data'. Layer containing viral concentration data for the bar and line graphs included on the SARS-CoV-2 Wastewater Dashboard

- ArcGIS item: https://www.arcgis.com/home/item.html?id=50407df1b56249958e77d739897d270c
- Service: https://services.arcgis.com/3xOwF6p0r7IHIjfn/arcgis/rest/services/COV_Graph_Data/FeatureServer
- Layer: `COVID_OW` (`esriGeometryPolygon`)
- Owner: `okla0002_uok`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
