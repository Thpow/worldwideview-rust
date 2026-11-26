# Approximate Fire Location Public — Point layer

WorldWideView Rust data-source package for `arcgis.bc7bf1d4224c.l0`.

ArcGIS FeatureServer layer 'Point layer' from 'Approximate Fire Location_Public'. This point layer is for identifying the approximate location of an active fire. It is used before a fire perimeter polygon is published as a way to plot the location as early as possible. Scanner communications and Flight Radar 24 are the source.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bc7bf1d4224c45cd86bde675ea4600ce
- Service: https://services2.arcgis.com/wEula7SYiezXcdRv/arcgis/rest/services/Approximate_Fire_Location_Public/FeatureServer
- Layer: `Point layer` (`esriGeometryPoint`)
- Owner: `bogren_MariposaCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
