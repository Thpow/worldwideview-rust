# shootings timezone

WorldWideView Rust data-source package for `arcgis.cce2e816f520.l0`.

ArcGIS FeatureServer layer 'shootings_timezone' from 'shootings_timezone'. City-wide shooting victims, including Police Officer-involved shootings. This dataset is a combination of fields from Officer Involved Shootings (OIS) data as well as fields from criminal shooting victim data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cce2e816f5204a00a48039e535375e83
- Service: https://services.arcgis.com/fLeGjb7u4uXqeF9q/arcgis/rest/services/shootings_timezone/FeatureServer
- Layer: `shootings_timezone` (`esriGeometryPoint`)
- Owner: `maps.phl.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
