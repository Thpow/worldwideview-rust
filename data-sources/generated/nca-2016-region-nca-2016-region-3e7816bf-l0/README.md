# NCA 2016 region

WorldWideView Rust data-source package for `arcgis.3e7816bf5150.l0`.

ArcGIS FeatureServer layer 'NCA_2016_region' from 'NCA_2016_region'. A feature layer of National Climate Assessment (2016 version) regions for the eastern United States. This map layer is associated with the Tree Atlas, a component of the Forest Ecosystem Atlas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3e7816bf51504b818485c0fa94c191b4
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/NCA_2016_region/FeatureServer
- Layer: `NCA_2016_region` (`esriGeometryPolygon`)
- Owner: `USFSNorthResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
