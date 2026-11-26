# World Volcanoes — Major Volcanoes

WorldWideView Rust data-source package for `arcgis.d62bd518b78e.l0`.

ArcGIS FeatureServer layer 'MajorVolcanoes' from 'World Volcanoes'. This data represents the location of volcanoes around the world.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d62bd518b78e436f879b2bda79ac2991
- Service: https://services.arcgis.com/ue9rwulIoeLEI9bj/arcgis/rest/services/VolcanoesFS/FeatureServer
- Layer: `MajorVolcanoes` (`esriGeometryPoint`)
- Owner: `EsriTrainingSvc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
