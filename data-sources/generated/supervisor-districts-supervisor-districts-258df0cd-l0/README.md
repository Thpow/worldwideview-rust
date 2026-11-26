# Supervisor Districts: Supervisor_Districts

WorldWideView Rust data-source package for `arcgis.258df0cde2db.l0`.

ArcGIS FeatureServer layer 'Supervisor_Districts' from 'Supervisor Districts'. Five (5) Supervisoral Districts of San Diego County adopted on December 14, 2021 with IRC approved technical changes on January 12, 2022. This dataset is a geoprocessing work using identity and the County boundary and new (1/12/2022) BOS districts. The work consists of calculating the land area of the BOS districts (excluding the ocean areas off sh

- ArcGIS item: https://www.arcgis.com/home/item.html?id=258df0cde2db4f53985ce7062425a88b
- Service: https://services1.arcgis.com/1vIhDJwtG5eNmiqX/arcgis/rest/services/Supervisor_Districts/FeatureServer
- Layer: `Supervisor_Districts` (`esriGeometryPolygon`)
- Owner: `oes_services`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
