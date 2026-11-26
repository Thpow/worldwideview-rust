# Danger d'avalanche — Carte d'avalanche

WorldWideView Rust data-source package for `arcgis.4ee3d453ad2f.l10`.

ArcGIS FeatureServer layer 'Carte d'avalanche' from 'Danger d'avalanche'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4ee3d453ad2f4bffad10905985669e41
- Service: https://services1.arcgis.com/rMlsWo8szOzlrpCq/arcgis/rest/services/DANAT_avalanche/FeatureServer
- Layer: `Carte d'avalanche` (`esriGeometryPolygon`)
- Owner: `ingeo_sit`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
