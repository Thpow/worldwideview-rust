# eastern USA Distrib

WorldWideView Rust data-source package for `arcgis.24a440c5ed1f.l0`.

ArcGIS FeatureServer layer 'eastern_USA_DISTRIB' from 'eastern_USA_DISTRIB'. A feature layer of the eastern United States. This map layer is associated with the Tree Atlas, a component of the Forest Ecosystem Atlas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=24a440c5ed1f4d33ac2586743a854e43
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/eastern_USA_DISTRIB/FeatureServer
- Layer: `eastern_USA_DISTRIB` (`esriGeometryPolygon`)
- Owner: `USFSNorthResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
