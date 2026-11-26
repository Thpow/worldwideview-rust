# Lots by Permissible Use — Commercial

WorldWideView Rust data-source package for `arcgis.d4abcd80cd6d.l0`.

ArcGIS FeatureServer layer 'Commercial' from 'Lots by Permissible Use'. UF Main Campus parking lots separated by approved decal usage.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d4abcd80cd6d408584dc56e6f4380e11
- Service: https://services9.arcgis.com/IiuFUnlkob76Az9k/arcgis/rest/services/Lots_by_Permissible_Use/FeatureServer
- Layer: `Commercial` (`esriGeometryPolygon`)
- Owner: `gis_ufgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
