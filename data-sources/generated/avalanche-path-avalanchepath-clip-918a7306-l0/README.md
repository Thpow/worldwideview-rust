# Avalanche Path — Avalanche Path Clip

WorldWideView Rust data-source package for `arcgis.918a7306656f.l0`.

ArcGIS FeatureServer layer 'AvalanchePath_Clip' from 'Avalanche Path'. This layer shows past avalanche paths in Washington with attributes such as area, name, elevation, runout, and more. The layer only shows past paths and does not predict future avalanches.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=918a7306656f4730916c7b0b3128107f
- Service: https://services6.arcgis.com/GWxg6t7KXELn1thE/arcgis/rest/services/AvalanchePath_Clip/FeatureServer
- Layer: `AvalanchePath_Clip` (`esriGeometryPolygon`)
- Owner: `kthomas_psrc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
