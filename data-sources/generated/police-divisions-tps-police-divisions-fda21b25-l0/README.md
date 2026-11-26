# Police Divisions: TPS_POLICE_DIVISIONS

WorldWideView Rust data-source package for `arcgis.fda21b25213c.l0`.

ArcGIS FeatureServer layer 'TPS_POLICE_DIVISIONS' from 'Police Divisions'. Police divisions (post D54/D55 amalgamation).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fda21b25213c4c07b08c5162cba5081f
- Service: https://services.arcgis.com/S9th0jAJ7bqgIRjw/arcgis/rest/services/TPS_POLICE_DIVISIONS/FeatureServer
- Layer: `TPS_POLICE_DIVISIONS` (`esriGeometryPolygon`)
- Owner: `TorontoPoliceService`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
